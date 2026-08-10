use crate::modules::effects::constants::{
    CHORUS_LFO_FREQUENCY_COEFFICIENT, CHORUS_LFO_FREQUENCY_SCALE_FACTOR,
};
use crate::synthesizer::midi_value_converters::{
    exponential_curve_filter_cutoff_from_normal_value, normal_value_to_unsigned_integer_range,
};
use accsyn_core::defaults::Defaults;
use accsyn_core::effects::{AudioEffect, EffectParameters};
use accsyn_core::math::exponential_curve_from_normal_value_and_coefficient;
use std::f32::consts::PI;
use strum::EnumCount as ModeCount;
use strum_macros::{EnumCount, EnumIter, FromRepr};

const MAX_FREQUENCY_PERCENT_OF_SAMPLE_RATE: f32 = 0.45;
const MINIMUM_RESONANCE: f32 = 0.005;
const MINIMUM_FREQUENCY: f32 = 20.0;

#[derive(Debug, Default, Clone, Copy)]
struct Coefficients {
    input_gain: f32,
    bandpass_gain: f32,
    lowpass_gain: f32,
    resonance: f32,
}

#[derive(Debug, Default)]
struct State {
    bandpass_integrator_state: f32,
    lowpass_integrator_state: f32,
}

#[derive(Default, Debug, Clone, EnumCount, EnumIter, FromRepr)]
enum Modes {
    #[default]
    LowPass,
    HighPass,
    BandPass,
    Notch,
}

impl Modes {
    pub fn from_index(index: usize) -> Self {
        Self::from_repr(index).unwrap_or_default()
    }

    pub fn from_normal_value(normal_value: f32) -> Self {
        let last_mode = Self::COUNT - 1;

        // The last mode is a static enum length and is well within the size of u32
        #[allow(clippy::cast_possible_truncation)]
        let index = normal_value_to_unsigned_integer_range(normal_value, 0, last_mode as u32);

        Self::from_index(index as usize)
    }
}

#[allow(dead_code)]
#[derive(Debug, Default)]
struct FilterOutputs {
    lowpass: f32,
    highpass: f32,
    bandpass: f32,
    notch: f32,
}

#[derive(Debug, Default)]
pub struct Filter {
    sample_rate: u32,
    cutoff_exponential_coefficient: f32,
    left_state: State,
    right_state: State,
}

impl Filter {
    pub fn new(sample_rate: u32) -> Self {
        log::debug!(target: "synthesizer::effects::filter", "Constructing Filter Effect Module");

        // Sample rate is always ≤ 192_000, within f32 precision (2²³ = 8_388_608)
        #[allow(clippy::cast_precision_loss)]
        let max_frequency = (sample_rate as f32 * MAX_FREQUENCY_PERCENT_OF_SAMPLE_RATE)
            .min(Defaults::MAX_FILTER_CUTOFF);

        let cutoff_exponential_coefficient = (max_frequency / MINIMUM_FREQUENCY).ln();

        Self {
            max_frequency,
            sample_rate,
            cutoff_exponential_coefficient,
            ..Default::default()
        }
    }
}

impl AudioEffect for Filter {
    fn process_samples(&mut self, samples: (f32, f32), effect: &EffectParameters) -> (f32, f32) {
        if !effect.is_enabled {
            return samples;
        }

        let resonance = (1.0 - effect.parameters[1]).max(MINIMUM_RESONANCE) * 2.0;
        let output_mode = Modes::from_normal_value(effect.parameters[2]);

        let frequency = exponential_curve_from_normal_value_and_coefficient(
            effect.parameters[0],
            self.cutoff_exponential_coefficient,
        ) * MINIMUM_FREQUENCY;

        #[allow(clippy::cast_precision_loss)]
        let cutoff_tangent = (PI * frequency / self.sample_rate as f32).tan();
        let input_gain = 1.0 / (1.0 + cutoff_tangent * (cutoff_tangent + resonance));
        let coefficients = Coefficients {
            input_gain,
            bandpass_gain: cutoff_tangent * input_gain,
            lowpass_gain: cutoff_tangent * cutoff_tangent * input_gain,
            resonance,
        };

        let left = apply_filter_to_sample(samples.0, &mut self.left_state, &coefficients);
        let right = apply_filter_to_sample(samples.1, &mut self.right_state, &coefficients);

        match output_mode {
            Modes::LowPass => (left.lowpass, right.lowpass),
            Modes::HighPass => (left.highpass, right.highpass),
            Modes::BandPass => (left.bandpass, right.bandpass),
            Modes::Notch => (left.notch, right.notch),
        }
    }
}

fn apply_filter_to_sample(
    sample: f32,
    state: &mut State,
    coefficients: &Coefficients,
) -> FilterOutputs {
    let bandpass_input = sample - state.lowpass_integrator_state;

    let bandpass = coefficients.input_gain * state.bandpass_integrator_state
        + coefficients.bandpass_gain * bandpass_input;

    let lowpass = state.lowpass_integrator_state
        + coefficients.bandpass_gain * state.bandpass_integrator_state
        + coefficients.lowpass_gain * bandpass_input;

    state.bandpass_integrator_state = 2.0 * bandpass - state.bandpass_integrator_state;
    state.lowpass_integrator_state = 2.0 * lowpass - state.lowpass_integrator_state;

    let highpass = sample - coefficients.resonance * bandpass - lowpass;
    let notch = sample - coefficients.resonance * bandpass;

    FilterOutputs {
        lowpass,
        highpass,
        bandpass,
        notch,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use accsyn_core::math::f32s_are_equal;

    fn effect_with(is_enabled: bool, parameters: Vec<f32>) -> EffectParameters {
        EffectParameters {
            name: String::new(),
            is_enabled,
            parameters,
        }
    }

    #[test]
    fn process_samples_returns_original_when_disabled() {
        let mut filter = Filter::new(48000);
        let effect = effect_with(false, vec![1.0, 0.0, 0.0, 0.0]);
        let input = (0.7, -0.4);

        let result = filter.process_samples(input, &effect);

        assert!(f32s_are_equal(result.0, 0.7));
        assert!(f32s_are_equal(result.1, -0.4));
    }

    #[test]
    fn new_caps_max_frequency_at_the_shared_filter_ceiling() {
        let filter = Filter::new(48000);
        // 0.45 * 48000 = 21600, capped at Defaults::MAX_FILTER_CUTOFF (20000).
        let expected = 20000.0;
        assert!(
            f32s_are_equal(filter.max_frequency, expected),
            "Expected: {expected}, got: {:?}",
            filter.max_frequency
        );

        let filter = Filter::new(44100);
        // 0.45 * 44100 stays under the ceiling.
        let expected = 19845.0;
        assert!(
            f32s_are_equal(filter.max_frequency, expected),
            "Expected: {expected}, got: {:?}",
            filter.max_frequency
        );
    }

    #[test]
    fn apply_filter_to_sample_matches_hand_derived_zdf_svf_values() {
        // g = k = 1.0 gives clean fractional coefficients, hand-derived from
        // the ZDF SVF equations in this file's trailing reference comment.
        // Two samples (impulse then silence) exercise the read-before-overwrite
        // ordering between the two persisted integrator states - the direct-form
        // filter this replaced was a case where getting that ordering wrong
        // still compiled and still produced plausible-looking output.
        let coefficients = Coefficients {
            input_gain: 1.0 / 3.0,
            bandpass_gain: 1.0 / 3.0,
            lowpass_gain: 1.0 / 3.0,
            resonance: 1.0,
        };
        let mut state = State::default();

        let first = apply_filter_to_sample(1.0, &mut state, &coefficients);
        let expected_first_lowpass = 1.0 / 3.0;
        let expected_first_bandpass = 1.0 / 3.0;
        let expected_first_highpass = 1.0 / 3.0;
        let expected_first_notch = 2.0 / 3.0;
        assert!(
            f32s_are_equal(first.lowpass, expected_first_lowpass),
            "Expected: {expected_first_lowpass}, got: {:?}",
            first.lowpass
        );
        assert!(
            f32s_are_equal(first.bandpass, expected_first_bandpass),
            "Expected: {expected_first_bandpass}, got: {:?}",
            first.bandpass
        );
        assert!(
            f32s_are_equal(first.highpass, expected_first_highpass),
            "Expected: {expected_first_highpass}, got: {:?}",
            first.highpass
        );
        assert!(
            f32s_are_equal(first.notch, expected_first_notch),
            "Expected: {expected_first_notch}, got: {:?}",
            first.notch
        );

        let second = apply_filter_to_sample(0.0, &mut state, &coefficients);
        let expected_second_lowpass = 2.0 / 3.0;
        let expected_second_bandpass = 0.0;
        let expected_second_highpass = -2.0 / 3.0;
        let expected_second_notch = 0.0;
        assert!(
            f32s_are_equal(second.lowpass, expected_second_lowpass),
            "Expected: {expected_second_lowpass}, got: {:?}",
            second.lowpass
        );
        assert!(
            f32s_are_equal(second.bandpass, expected_second_bandpass),
            "Expected: {expected_second_bandpass}, got: {:?}",
            second.bandpass
        );
        assert!(
            f32s_are_equal(second.highpass, expected_second_highpass),
            "Expected: {expected_second_highpass}, got: {:?}",
            second.highpass
        );
        assert!(
            f32s_are_equal(second.notch, expected_second_notch),
            "Expected: {expected_second_notch}, got: {:?}",
            second.notch
        );
    }

    #[test]
    fn process_samples_stays_finite_across_full_parameter_square() {
        // Covers the two corners that mattered for the direct-form filter this
        // replaced (wide-open+no-resonance was its worst case for stability),
        // plus full resonance (damping = 0, true self-oscillation) and closed.
        let corners = [[1.0_f32, 0.0], [1.0, 1.0], [0.0, 0.0], [0.0, 1.0]];

        for [cutoff, resonance] in corners {
            let mut filter = Filter::new(48000);
            let effect = effect_with(true, vec![cutoff, resonance, 0.0, 0.0]);

            let mut output = filter.process_samples((1.0, -1.0), &effect);
            for _ in 0..5000 {
                output = filter.process_samples((0.0, 0.0), &effect);
                assert!(
                    output.0.is_finite() && output.1.is_finite(),
                    "Filter diverged at cutoff={cutoff}, resonance={resonance}: {output:?}"
                );
            }
            assert!(
                output.0.abs() < 100.0 && output.1.abs() < 100.0,
                "Filter output unexpectedly large at cutoff={cutoff}, resonance={resonance}: {output:?}"
            );
        }
    }
}
