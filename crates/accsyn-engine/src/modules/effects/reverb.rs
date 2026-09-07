use crate::modules::effects;
use crate::modules::effects::constants::{
    DELAY_SMOOTHING_FACTOR, MAX_DELAY_SAMPLES, MIN_DELAY_SAMPLES,
};
use crate::modules::effects::{AudioEffect, Parameters, wet_dry_blend};
use accsyn_core::casting::f32_to_usize_clamped;

// Ensure MAX_DELAY_SAMPLES is a power of 2 to guarantee the bitwise wrapping logic is safe
const _: () = assert!(MAX_DELAY_SAMPLES.is_power_of_two());
const SIZE_FLOOR: f32 = 0.2;
const SIZE_RANGE: f32 = 0.6;
const LENGTH_COEFFICIENT: f32 = 0.6;
const AMOUNT_COEFFICIENT: f32 = 0.5;

struct DelayLine {
    buffer: Vec<f32>,
    base_delay_sample_count: f32,
    decay: f32,
    current_delay_sample_index: f32,
    previous_output: f32,
}

impl DelayLine {
    pub fn delayed_sample_count(&mut self, size: f32, sample_rate: f32) -> usize {
        let new_base_delay_sample_count = samples_from_milliseconds(
            self.base_delay_sample_count.mul_add(size, SIZE_FLOOR),
            sample_rate,
        );
        self.current_delay_sample_index = (new_base_delay_sample_count
            - self.current_delay_sample_index)
            .mul_add(DELAY_SMOOTHING_FACTOR, self.current_delay_sample_index);
        f32_to_usize_clamped(self.current_delay_sample_index.floor())
    }
}

impl Default for DelayLine {
    fn default() -> Self {
        // MIN_DELAY_SAMPLES is a small constant (delay samples count) that is within f32 precision
        #[allow(clippy::cast_precision_loss)]
        let current_delay_samples = MIN_DELAY_SAMPLES as f32;

        Self {
            buffer: vec![0.0; MAX_DELAY_SAMPLES as usize],
            base_delay_sample_count: 101.0,
            decay: 0.4,
            current_delay_sample_index: current_delay_samples,
            previous_output: 0.0,
        }
    }
}

pub struct Reverb {
    delay_line1: DelayLine,
    delay_line2: DelayLine,
    delay_line3: DelayLine,
    delay_line4: DelayLine,
    write_index: usize,
    is_enabled: bool,
    sample_rate: f32,
}

impl Reverb {
    pub fn new(sample_rate: u32) -> Self {
        log::debug!(target: "synthesizer::effects::reverb", "Constructing Reverb Effect Module");

        let delay_line1 = DelayLine {
            base_delay_sample_count: 101.0,
            decay: 0.4,
            ..Default::default()
        };

        let delay_line2 = DelayLine {
            base_delay_sample_count: 143.0,
            decay: 0.37,
            ..Default::default()
        };

        let delay_line3 = DelayLine {
            base_delay_sample_count: 165.0,
            decay: 0.333,
            ..Default::default()
        };

        let delay_line4 = DelayLine {
            base_delay_sample_count: 177.0,
            decay: 0.3,
            ..Default::default()
        };

        // Sample rate is constrained by a max sample rate constant that is within f32 precision
        #[allow(clippy::cast_precision_loss)]
        let sample_rate = sample_rate as f32;

        Self {
            delay_line1,
            delay_line2,
            delay_line3,
            delay_line4,
            write_index: 0,
            is_enabled: false,
            sample_rate,
        }
    }

    fn reset(&mut self) {
        self.delay_line1.buffer.fill(0.0);
        self.delay_line2.buffer.fill(0.0);
        self.delay_line3.buffer.fill(0.0);
        self.delay_line4.buffer.fill(0.0);
        self.write_index = 0;
        // MIN_DELAY_SAMPLES is a small constant (delay samples count), within f32 precision
        #[allow(clippy::cast_precision_loss)]
        let current_delay_samples = MIN_DELAY_SAMPLES as f32;
        self.delay_line1.current_delay_sample_index = current_delay_samples;
        self.delay_line2.current_delay_sample_index = current_delay_samples;
        self.delay_line3.current_delay_sample_index = current_delay_samples;
        self.delay_line4.current_delay_sample_index = current_delay_samples;
    }
}

impl AudioEffect for Reverb {
    fn process_samples(&mut self, samples: (f32, f32), effect: &Parameters) -> (f32, f32) {
        if self.is_enabled && !effect.is_enabled {
            self.reset();
        }

        self.is_enabled = effect.is_enabled;

        if !self.is_enabled {
            return samples;
        }

        let amount = effect.parameters[0] * AMOUNT_COEFFICIENT;
        let size = effect.parameters[1].mul_add(SIZE_RANGE, SIZE_FLOOR);
        let length = effect.parameters[2] * LENGTH_COEFFICIENT;

        let buffer_len = MAX_DELAY_SAMPLES as usize;

        let delay_line1_new_index = self
            .delay_line1
            .delayed_sample_count(size, self.sample_rate);
        let interpolated_samples_1 = delayed_sample_from_buffer(
            &mut self.delay_line1,
            self.write_index,
            delay_line1_new_index,
        );
        let delay_line2_new_index = self
            .delay_line2
            .delayed_sample_count(size, self.sample_rate);
        let interpolated_samples_2 = delayed_sample_from_buffer(
            &mut self.delay_line2,
            self.write_index,
            delay_line2_new_index,
        );
        let delay_line3_new_index = self
            .delay_line3
            .delayed_sample_count(size, self.sample_rate);
        let interpolated_samples_3 = delayed_sample_from_buffer(
            &mut self.delay_line3,
            self.write_index,
            delay_line3_new_index,
        );
        let delay_line4_new_index = self
            .delay_line4
            .delayed_sample_count(size, self.sample_rate);
        let interpolated_samples_4 = delayed_sample_from_buffer(
            &mut self.delay_line4,
            self.write_index,
            delay_line4_new_index,
        );

        let (output_left, output_right) = wet_dry_blend(
            samples,
            (interpolated_samples_1, interpolated_samples_2),
            amount,
        );

        let cross_coupling_matrix1 = [
            output_left + output_right,
            output_left - output_right,
            interpolated_samples_3 + interpolated_samples_4,
            interpolated_samples_3 - interpolated_samples_4,
        ];

        let cross_coupling_matrix2 = [
            cross_coupling_matrix1[0] + cross_coupling_matrix1[2],
            cross_coupling_matrix1[1] + cross_coupling_matrix1[3],
            cross_coupling_matrix1[0] - cross_coupling_matrix1[2],
            cross_coupling_matrix1[1] - cross_coupling_matrix1[3],
        ];

        self.delay_line1.previous_output = cross_coupling_matrix2[0];
        self.delay_line2.previous_output = cross_coupling_matrix2[1];
        self.delay_line3.previous_output = cross_coupling_matrix2[2];
        self.delay_line4.previous_output = cross_coupling_matrix2[3];

        self.delay_line1.buffer[self.write_index] =
            self.delay_line1.previous_output * self.delay_line1.decay * (1.0 + length);
        self.delay_line2.buffer[self.write_index] =
            self.delay_line2.previous_output * self.delay_line2.decay * (1.0 + length);
        self.delay_line3.buffer[self.write_index] =
            self.delay_line3.previous_output * self.delay_line3.decay * (1.0 + length);
        self.delay_line4.buffer[self.write_index] =
            self.delay_line4.previous_output * self.delay_line4.decay * (1.0 + length);

        self.write_index = (self.write_index + 1) & (buffer_len - 1);

        (output_left, output_right)
    }
}

fn delayed_sample_from_buffer(
    delay_line: &mut DelayLine,
    write_index: usize,
    new_sample_index: usize,
) -> f32 {
    let buffer_len = MAX_DELAY_SAMPLES as usize;
    // MAX_DELAY_SAMPLES is a small constant that constrains the buffers size that is within f32 precision
    #[allow(clippy::cast_precision_loss)]
    let fractional_index = delay_line.current_delay_sample_index - new_sample_index as f32;
    let read_index = (write_index + buffer_len - new_sample_index) & (buffer_len - 1);
    let read_index_next = (read_index + buffer_len - 1) & (buffer_len - 1);
    let buffer_sample = delay_line.buffer[read_index];
    let buffer_sample_next = delay_line.buffer[read_index_next];
    effects::interpolate_single_sample(buffer_sample, buffer_sample_next, fractional_index)
}

fn samples_from_milliseconds(milliseconds: f32, sample_rate: f32) -> f32 {
    let seconds = milliseconds * 0.001;
    (seconds * sample_rate).floor()
}

#[cfg(test)]
mod tests {
    use super::*;
    use accsyn_core::math::f32s_are_equal;

    #[test]
    fn reverb_process_samples_returns_original_when_disabled() {
        let mut reverb = Reverb::new(48000);
        let effect = Parameters {
            is_enabled: false,
            parameters: [0.5, 0.5, 0.5, 0.0],
        };
        let input = (0.7, -0.4);

        let result = reverb.process_samples(input, &effect);

        assert!(f32s_are_equal(result.0, 0.7));
        assert!(f32s_are_equal(result.1, -0.4));
    }

    #[test]
    fn reverb_process_samples_does_not_advance_when_disabled() {
        let mut reverb = Reverb::new(48000);
        assert!(!reverb.is_enabled);
        let initial_write_index = reverb.write_index;

        let disabled = Parameters {
            is_enabled: false,
            parameters: [0.5, 0.5, 0.5, 0.0],
        };
        reverb.process_samples((0.5, 0.5), &disabled);

        assert!(!reverb.is_enabled);
        assert_eq!(reverb.write_index, initial_write_index);
    }

    #[test]
    fn reverb_process_samples_advances_write_index_when_enabled() {
        let mut reverb = Reverb::new(48000);
        let enabled = Parameters {
            is_enabled: true,
            parameters: [0.5, 0.5, 0.5, 0.0],
        };
        assert_eq!(reverb.write_index, 0);

        reverb.process_samples((0.5, 0.5), &enabled);

        assert_eq!(reverb.write_index, 1);
    }

    #[test]
    fn reverb_process_samples_resets_all_lines_when_disabled_after_enabled() {
        let mut reverb = Reverb::new(48000);
        let enabled = Parameters {
            is_enabled: true,
            parameters: [0.5, 0.5, 0.5, 0.0],
        };
        reverb.process_samples((0.5, 0.5), &enabled);
        assert_eq!(reverb.write_index, 1);
        assert!(reverb.is_enabled);

        let disabled = Parameters {
            is_enabled: false,
            ..enabled
        };
        reverb.process_samples((0.5, 0.5), &disabled);

        assert_eq!(reverb.write_index, 0);
        assert!(!reverb.is_enabled);
        // MIN_DELAY_SAMPLES is a small constant (delay samples count), within f32 precision
        #[allow(clippy::cast_precision_loss)]
        let min_delay_samples_f32 = MIN_DELAY_SAMPLES as f32;
        for line in [
            &reverb.delay_line1,
            &reverb.delay_line2,
            &reverb.delay_line3,
            &reverb.delay_line4,
        ] {
            assert!(
                line.buffer.iter().all(|&s| f32s_are_equal(s, 0.0)),
                "reset() must clear every line's buffer, not just delay_line1's"
            );
            assert!(f32s_are_equal(
                line.current_delay_sample_index,
                min_delay_samples_f32
            ));
        }
    }

    fn stereo_traces_are_equal(a: &[(f32, f32)], b: &[(f32, f32)]) -> bool {
        a.len() == b.len()
            && a.iter()
                .zip(b)
                .all(|(x, y)| f32s_are_equal(x.0, y.0) && f32s_are_equal(x.1, y.1))
    }

    /// Drives a reverb into a non-default state (real, non-silent content in all four line
    /// buffers, non-default `current_delay_sample_index` on each line), resets it via the
    /// production disable-after-enable path, and confirms it then behaves identically to a
    /// brand-new instance for the same subsequent input. Catches any state `reset()` omits across
    /// the four independent lines (buffer content, write index, or per-line delay-time smoothing
    /// state) that a targeted field assertion might miss.
    #[test]
    fn a_reset_reverb_matches_a_fresh_reverb_for_the_same_input() {
        let enabled = Parameters {
            is_enabled: true,
            parameters: [0.7, 0.5, 0.6, 0.0],
        };
        let disabled = Parameters {
            is_enabled: false,
            ..enabled
        };

        let mut reverb = Reverb::new(48000);
        for i in 0..64 {
            #[allow(clippy::cast_precision_loss)]
            let t = i as f32 * 0.1;
            reverb.process_samples((0.5 * t.sin(), -0.3 * t.cos()), &enabled);
        }
        // Confirm it actually drifted into a non-default state before resetting.
        assert_ne!(
            reverb.write_index, 0,
            "test setup assumption: driving the reverb should leave it in a non-default state"
        );
        reverb.process_samples((0.0, 0.0), &disabled); // triggers reset() via the production path

        let mut fresh = Reverb::new(48000);

        let input: Vec<(f32, f32)> = (0..20)
            .map(|i| {
                #[allow(clippy::cast_precision_loss)]
                let t = i as f32 * 0.13;
                (0.4 * t.sin(), 0.4 * (t + 2.0).cos())
            })
            .collect();

        let reset_trace: Vec<(f32, f32)> = input
            .iter()
            .map(|&sample| reverb.process_samples(sample, &enabled))
            .collect();
        let fresh_trace: Vec<(f32, f32)> = input
            .iter()
            .map(|&sample| fresh.process_samples(sample, &enabled))
            .collect();

        assert!(
            stereo_traces_are_equal(&reset_trace, &fresh_trace),
            "a reset reverb should behave identically to a fresh reverb for the same input: \
             got {reset_trace:?}, expected {fresh_trace:?}"
        );
    }

    #[test]
    fn delayed_sample_from_buffer_interpolates_seeded_buffer_values() {
        let mut delay_line = DelayLine::default();
        let write_index = 5;
        // read_index = (5 + buffer_len - 3) & (buffer_len - 1) == 2, read_index_next == 1
        delay_line.buffer[2] = 0.4;
        delay_line.buffer[1] = 0.8;
        delay_line.current_delay_sample_index = 3.25;

        let result = delayed_sample_from_buffer(&mut delay_line, write_index, 3);

        let expected = 0.5;
        assert!(
            f32s_are_equal(result, expected),
            "Expected {expected}, got {result}"
        );
    }

    #[test]
    fn delayed_sample_from_buffer_wraps_read_index_to_end_of_buffer() {
        let mut delay_line = DelayLine::default();
        let write_index = 0;
        let buffer_len = delay_line.buffer.len();
        // read_index = (0 + buffer_len - 1) & (buffer_len - 1) == buffer_len - 1, read_index_next == buffer_len - 2
        delay_line.buffer[buffer_len - 1] = 0.9;
        delay_line.buffer[buffer_len - 2] = 0.1;
        delay_line.current_delay_sample_index = 1.5;

        let result = delayed_sample_from_buffer(&mut delay_line, write_index, 1);

        let expected = 0.5;
        assert!(
            f32s_are_equal(result, expected),
            "Expected {expected}, got {result}"
        );
    }

    /// Golden value compiled from the exact same formula/constants rather than hand-computed
    /// (see AGENTS.md guidance on `f32` golden-value tests): 101ms at 48kHz floors to exactly
    /// 4848.0 with no floating-point boundary risk.
    #[test]
    fn samples_from_milliseconds_converts_ms_to_a_floored_sample_count() {
        let result = samples_from_milliseconds(101.0, 48000.0);

        let expected = 4848.0;
        assert!(
            f32s_are_equal(result, expected),
            "Expected {expected}, got {result}"
        );
    }

    /// On the very first `process_samples` call every line's buffer is still all-zero, so all
    /// four `interpolated_samples_*` reads are silence regardless of `size` (it only changes
    /// *where* the dead buffer is read from). That collapses the 4x4 Hadamard mix down to a
    /// closed form: `cross3`/`cross4` (built from lines 3/4) are zero, so `verbed_1 == verbed_3`
    /// and `verbed_2 == verbed_4`. Derives its expected values from the production `wet_dry_blend`
    /// helper and the effect's own tuning constants/decay values, rather than hand-computing the
    /// trig, so it can't drift from the real formula.
    #[test]
    fn reverb_process_samples_writes_matrix_mixed_feedback_on_first_sample() {
        let mut reverb = Reverb::new(48000);
        let effect = Parameters {
            is_enabled: true,
            parameters: [1.0, 0.5, 1.0, 0.0],
        };
        let input = (0.6, -0.2);

        let amount = effect.parameters[0] * AMOUNT_COEFFICIENT;
        let length = effect.parameters[2] * LENGTH_COEFFICIENT;
        let (expected_left, expected_right) = wet_dry_blend(input, (0.0, 0.0), amount);

        let result = reverb.process_samples(input, &effect);

        assert!(f32s_are_equal(result.0, expected_left));
        assert!(f32s_are_equal(result.1, expected_right));

        let cross1 = expected_left + expected_right;
        let cross2 = expected_left - expected_right;
        let scale = 1.0 + length;
        assert!(f32s_are_equal(
            reverb.delay_line1.buffer[0],
            cross1 * reverb.delay_line1.decay * scale
        ));
        assert!(f32s_are_equal(
            reverb.delay_line2.buffer[0],
            cross2 * reverb.delay_line2.decay * scale
        ));
        assert!(f32s_are_equal(
            reverb.delay_line3.buffer[0],
            cross1 * reverb.delay_line3.decay * scale
        ));
        assert!(f32s_are_equal(
            reverb.delay_line4.buffer[0],
            cross2 * reverb.delay_line4.decay * scale
        ));
    }
}
