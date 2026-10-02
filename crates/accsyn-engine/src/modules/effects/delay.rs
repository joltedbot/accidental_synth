use crate::modules::effects;
use crate::modules::effects::constants::{
    DELAY_SMOOTHING_FACTOR, MAX_DELAY_SAMPLES, MIN_DELAY_SAMPLES,
};
use crate::modules::effects::{AudioEffect, Parameters, wet_dry_blend};
use crate::modules::lfo::Lfo;
use crate::modules::oscillator::WaveShape;
use crate::modules::phase_shift_all_pass::PhaseShiftAllPass;
use crate::synthesizer::midi_value_converters::{
    normal_value_to_bool, normal_value_to_unsigned_integer_range,
};
use accsyn_core::casting::f32_to_usize_clamped;

// Ensure MAX_DELAY_SAMPLES is a power of 2 to guarantee the bitwise wrapping logic is safe
const _: () = assert!(MAX_DELAY_SAMPLES.is_power_of_two());
const MAX_PHASE_FREQUENCY: f32 = 2.5;
const MIN_PHASE_FREQUENCY: f32 = 1.0;
const PHASE_FREQUENCY_RANGE: f32 = MAX_PHASE_FREQUENCY - MIN_PHASE_FREQUENCY;

pub struct Delay {
    buffer: Vec<(f32, f32)>,
    write_index: usize,
    is_enabled: bool,
    first_all_pass: PhaseShiftAllPass,
    second_all_pass: PhaseShiftAllPass,
    phase_lfo: Lfo,
    number_of_delay_samples: f32,
}

impl Delay {
    pub fn new(sample_rate: u32) -> Self {
        log::debug!(target: "synthesizer::effects::delay", "Constructing Delay Effect Module");

        let buffer = vec![(0.0, 0.0); MAX_DELAY_SAMPLES as usize];

        // MIN_DELAY_SAMPLES is a small constant (delay samples count), within f32 precision (2²³ = 8_388_608)
        #[allow(clippy::cast_precision_loss)]
        let current_delay_samples = MIN_DELAY_SAMPLES as f32;

        let mut lfo = Lfo::new(sample_rate);
        lfo.set_frequency(MAX_PHASE_FREQUENCY);
        lfo.set_wave_shape(WaveShape::Triangle as u8);

        Self {
            buffer,
            write_index: 0,
            is_enabled: false,
            first_all_pass: PhaseShiftAllPass::new(sample_rate),
            second_all_pass: PhaseShiftAllPass::new(sample_rate),
            phase_lfo: lfo,
            number_of_delay_samples: current_delay_samples,
        }
    }

    fn reset(&mut self) {
        self.buffer.fill((0.0, 0.0));
        self.write_index = 0;
        // MIN_DELAY_SAMPLES is a small constant (delay samples count), within f32 precision (2²³ = 8_388_608)
        #[allow(clippy::cast_precision_loss)]
        let current_delay_samples = MIN_DELAY_SAMPLES as f32;
        self.number_of_delay_samples = current_delay_samples;
        self.phase_lfo.set_phase(0.0);
    }

    fn delayed_samples_from_buffer(
        &self,
        buffer_len: usize,
        samples_count: f32,
        new_samples_count: usize,
    ) -> (f32, f32) {
        // new_samples_count is bounded by MAX_DELAY_SAMPLES (a small constant), within f32 precision (2²³ = 8_388_608)
        #[allow(clippy::cast_precision_loss)]
        let fractional_index1 = samples_count - new_samples_count as f32;
        let read_index = (self.write_index + buffer_len - new_samples_count) & (buffer_len - 1);
        let read_index_next = (read_index + buffer_len - 1) & (buffer_len - 1);
        let buffer_samples = self.buffer[read_index];
        let buffer_samples_next = self.buffer[read_index_next];
        let (interpolated_left, interpolated_right) =
            effects::interpolate_samples(buffer_samples, buffer_samples_next, fractional_index1);
        (interpolated_left, interpolated_right)
    }
}

impl AudioEffect for Delay {
    fn process_samples(&mut self, samples: (f32, f32), effect: &Parameters) -> (f32, f32) {
        if self.is_enabled && !effect.is_enabled {
            self.reset();
        }

        self.is_enabled = effect.is_enabled;

        if !self.is_enabled {
            return samples;
        }

        let amount = effect.parameters[0];
        let time = effect.parameters[1];
        let decay = effect.parameters[2];
        let phaser_is_enabled = normal_value_to_bool(effect.parameters[3]);

        self.phase_lfo
            .set_frequency(MIN_PHASE_FREQUENCY + (PHASE_FREQUENCY_RANGE * (1.0 - decay)));

        // Delay sample count is bounded by MAX_DELAY_SAMPLES, within f32 precision (2²³ = 8_388_608)
        #[allow(clippy::cast_precision_loss)]
        let target_delay =
            normal_value_to_unsigned_integer_range(time, MIN_DELAY_SAMPLES, MAX_DELAY_SAMPLES)
                as f32;

        let buffer_len = self.buffer.len();
        self.number_of_delay_samples = (target_delay - self.number_of_delay_samples)
            .mul_add(DELAY_SMOOTHING_FACTOR, self.number_of_delay_samples);
        let number_of_delay_samples = f32_to_usize_clamped(self.number_of_delay_samples.floor());
        let delay_buffer_samples = self.delayed_samples_from_buffer(
            buffer_len,
            self.number_of_delay_samples,
            number_of_delay_samples,
        );

        let phased_samples = if phaser_is_enabled {
            let lfo_value = self.phase_lfo.generate(None);
            self.second_all_pass.process(
                self.first_all_pass.process(delay_buffer_samples, lfo_value),
                lfo_value,
            )
        } else {
            delay_buffer_samples
        };

        let feedback_samples = (
            samples.0 + (phased_samples.0 * decay),
            samples.1 + (phased_samples.1 * decay),
        );

        self.buffer[self.write_index] = feedback_samples;

        self.write_index = (self.write_index + 1) & (buffer_len - 1);

        wet_dry_blend(samples, feedback_samples, amount)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use accsyn_core::math::f32s_are_equal;

    #[test]
    fn delay_process_samples_returns_original_when_disabled() {
        let mut delay = Delay::new(48000);
        let effect = Parameters {
            is_enabled: false,
            parameters: [0.5, 0.5, 0.5, 0.0],
        };
        let input = (0.7, -0.4);

        let result = delay.process_samples(input, &effect);

        assert!(f32s_are_equal(result.0, 0.7));
        assert!(f32s_are_equal(result.1, -0.4));
    }

    #[test]
    fn delay_process_samples_fills_buffer_when_buffer_not_full() {
        let mut delay = Delay::new(48000);
        let effect = Parameters {
            is_enabled: true,
            parameters: [0.5, 0.5, 0.5, 0.0],
        };
        let input = (0.5, 0.5);

        // Buffer starts pre-allocated
        assert_eq!(delay.buffer.len(), MAX_DELAY_SAMPLES as usize);
        assert_eq!(delay.write_index, 0);

        // Process first sample
        let _result = delay.process_samples(input, &effect);

        // Write index should have advanced
        assert_eq!(delay.write_index, 1);
    }

    #[test]
    fn delay_process_samples_resets_buffer_when_disabled_after_enabled() {
        let mut delay = Delay::new(48000);

        // Enable and process samples to fill buffer
        let enabled_effect = Parameters {
            is_enabled: true,
            parameters: [0.5, 0.5, 0.5, 0.0],
        };
        delay.process_samples((0.5, 0.5), &enabled_effect);
        assert_eq!(delay.write_index, 1);
        assert!(delay.is_enabled);

        // Disable effect - should trigger reset
        let disabled_effect = Parameters {
            is_enabled: false,
            parameters: [0.5, 0.5, 0.5, 0.0],
        };
        delay.process_samples((0.5, 0.5), &disabled_effect);

        // Buffer should be reset (cleared to zeros and write_index reset)
        assert_eq!(delay.write_index, 0);
        assert!(!delay.is_enabled);
        // Verify buffer was cleared
        assert!(
            delay
                .buffer
                .iter()
                .all(|&s| f32s_are_equal(s.0, 0.0) && f32s_are_equal(s.1, 0.0))
        );
    }

    #[test]
    fn delay_process_samples_does_not_buffer_when_disabled() {
        let mut delay = Delay::new(48000);

        // Start disabled
        assert!(!delay.is_enabled);
        let initial_write_index = delay.write_index;

        // Process with disabled effect - should not modify write index
        let disabled_effect = Parameters {
            is_enabled: false,
            parameters: [0.5, 0.5, 0.5, 0.0],
        };
        delay.process_samples((0.5, 0.5), &disabled_effect);

        // Should still be disabled with unchanged write index
        assert!(!delay.is_enabled);
        assert_eq!(delay.write_index, initial_write_index);
    }

    #[test]
    fn delay_process_samples_blends_only_the_input_when_buffer_filling() {
        let mut delay = Delay::new(48000);
        let effect = Parameters {
            is_enabled: true,
            parameters: [0.5, 0.5, 0.5, 0.0],
        };
        let input = (0.8, -0.6);

        // The buffer is still silent, so the wet signal is just the input fed back with no echo.
        // The dry/wet blend is equal-power: dry * cos(angle) + wet * sin(angle), angle = pi/4.
        let blend_gain = std::f32::consts::FRAC_PI_4.cos() + std::f32::consts::FRAC_PI_4.sin();
        let expected_left = 0.8 * blend_gain;
        let expected_right = -0.6 * blend_gain;

        let result = delay.process_samples(input, &effect);

        assert!(
            f32s_are_equal(result.0, expected_left),
            "Expected: {expected_left}, got: {:?}",
            result.0
        );
        assert!(
            f32s_are_equal(result.1, expected_right),
            "Expected: {expected_right}, got: {:?}",
            result.1
        );
    }

    #[test]
    fn delayed_samples_from_buffer_interpolates_seeded_buffer_values() {
        let mut delay = Delay::new(48000);
        delay.write_index = 5;
        let buffer_len = delay.buffer.len();
        // read_index = (5 + buffer_len - 3) & (buffer_len - 1) == 2, read_index_next == 1
        delay.buffer[2] = (0.4, -0.2);
        delay.buffer[1] = (0.8, -0.6);

        let result = delay.delayed_samples_from_buffer(buffer_len, 3.25, 3);

        let expected = (0.5, -0.3);
        assert!(
            f32s_are_equal(result.0, expected.0),
            "Expected {}, got {}",
            expected.0,
            result.0
        );
        assert!(
            f32s_are_equal(result.1, expected.1),
            "Expected {}, got {}",
            expected.1,
            result.1
        );
    }

    #[test]
    fn delayed_samples_from_buffer_wraps_read_index_to_end_of_buffer() {
        let mut delay = Delay::new(48000);
        delay.write_index = 0;
        let buffer_len = delay.buffer.len();
        // read_index = (0 + buffer_len - 1) & (buffer_len - 1) == buffer_len - 1, read_index_next == buffer_len - 2
        delay.buffer[buffer_len - 1] = (0.9, -0.1);
        delay.buffer[buffer_len - 2] = (0.1, 0.9);

        let result = delay.delayed_samples_from_buffer(buffer_len, 1.5, 1);

        let expected = (0.5, 0.4);
        assert!(
            f32s_are_equal(result.0, expected.0),
            "Expected {}, got {}",
            expected.0,
            result.0
        );
        assert!(
            f32s_are_equal(result.1, expected.1),
            "Expected {}, got {}",
            expected.1,
            result.1
        );
    }

    #[test]
    fn delay_process_samples_outputs_impulse_after_delay_time_elapses() {
        let mut delay = Delay::new(48000);
        // amount=1.0, position=0.0 (-> MIN_DELAY_SAMPLES), feedback=1.0
        let effect = Parameters {
            is_enabled: true,
            parameters: [1.0, 0.0, 1.0, 0.0],
        };
        let impulse = (0.9, -0.9);
        let silence = (0.0, 0.0);

        let first_output = delay.process_samples(impulse, &effect);
        assert!(f32s_are_equal(first_output.0, impulse.0));
        assert!(f32s_are_equal(first_output.1, impulse.1));

        let mut last_output = (0.0, 0.0);
        for _ in 0..MIN_DELAY_SAMPLES {
            last_output = delay.process_samples(silence, &effect);
        }

        assert!(
            f32s_are_equal(last_output.0, impulse.0),
            "Expected delayed impulse {}, got {}",
            impulse.0,
            last_output.0
        );
        assert!(
            f32s_are_equal(last_output.1, impulse.1),
            "Expected delayed impulse {}, got {}",
            impulse.1,
            last_output.1
        );
    }

    fn stereo_traces_are_equal(a: &[(f32, f32)], b: &[(f32, f32)]) -> bool {
        a.len() == b.len()
            && a.iter()
                .zip(b)
                .all(|(x, y)| f32s_are_equal(x.0, y.0) && f32s_are_equal(x.1, y.1))
    }

    /// Drives a delay into a non-default state (real, non-silent content in the buffer, a
    /// non-default `number_of_delay_samples`), resets it via the production disable-after-enable
    /// path, and confirms it then behaves identically to a brand-new instance for the same
    /// subsequent input. Catches any state `reset()` omits (buffer content, write index, or
    /// delay-time smoothing state) that a targeted field assertion might miss.
    #[test]
    fn a_reset_delay_matches_a_fresh_delay_for_the_same_input() {
        let enabled = Parameters {
            is_enabled: true,
            parameters: [0.7, 0.5, 0.6, 0.0],
        };
        let disabled = Parameters {
            is_enabled: false,
            ..enabled
        };

        let mut delay = Delay::new(48000);
        for i in 0..64 {
            #[allow(clippy::cast_precision_loss)]
            let t = i as f32 * 0.1;
            delay.process_samples((0.5 * t.sin(), -0.3 * t.cos()), &enabled);
        }
        // Confirm it actually drifted into a non-default state before resetting.
        #[allow(clippy::cast_precision_loss)]
        let min_delay_samples_f32 = MIN_DELAY_SAMPLES as f32;
        assert!(
            !f32s_are_equal(delay.number_of_delay_samples, min_delay_samples_f32)
                || delay.write_index != 0,
            "test setup assumption: driving the delay should leave it in a non-default state"
        );
        delay.process_samples((0.0, 0.0), &disabled); // triggers reset() via the production path

        let mut fresh = Delay::new(48000);

        let input: Vec<(f32, f32)> = (0..20)
            .map(|i| {
                #[allow(clippy::cast_precision_loss)]
                let t = i as f32 * 0.13;
                (0.4 * t.sin(), 0.4 * (t + 2.0).cos())
            })
            .collect();

        let reset_trace: Vec<(f32, f32)> = input
            .iter()
            .map(|&sample| delay.process_samples(sample, &enabled))
            .collect();
        let fresh_trace: Vec<(f32, f32)> = input
            .iter()
            .map(|&sample| fresh.process_samples(sample, &enabled))
            .collect();

        assert!(
            stereo_traces_are_equal(&reset_trace, &fresh_trace),
            "a reset delay should behave identically to a fresh delay for the same input: \
             got {reset_trace:?}, expected {fresh_trace:?}"
        );
    }
}
