use crate::modules::effects::{AudioEffect, Parameters};

pub struct Gate {}

impl Gate {
    pub fn new() -> Self {
        log::debug!(target: "synthesizer::effects::gate", "Constructing Gate Effect Module");

        Self {}
    }
}

impl AudioEffect for Gate {
    fn process_samples(&mut self, samples: (f32, f32), effect: &Parameters) -> (f32, f32) {
        if !effect.is_enabled || effect.parameters[0] == 0.0 {
            return samples;
        }

        (
            gate_sample(samples.0, &effect.parameters),
            gate_sample(samples.1, &effect.parameters),
        )
    }
}

fn gate_sample(sample: f32, parameters: &[f32]) -> f32 {
    let sample_sign = sample.signum();
    let sample_magnitude = sample.abs();
    let squared_threshold = parameters[0] * parameters[0];
    let pre_gain = parameters[1];
    let post_gain = parameters[2];
    let notch_enabled = parameters[3];

    let mut boosted_sample_magnitude = sample_magnitude * pre_gain;
    let is_below_threshold = boosted_sample_magnitude < squared_threshold;

    let gated_magnitude = if notch_enabled > 0.0 {
        0.0
    } else {
        squared_threshold
    };

    if is_below_threshold {
        boosted_sample_magnitude = gated_magnitude;
    }

    boosted_sample_magnitude * sample_sign * post_gain
}

#[cfg(test)]
mod tests {
    use super::*;
    use accsyn_core::math::f32s_are_equal;

    // The threshold parameter is squared before use (THRESHOLD_EXPONENT = 2.0), so a threshold
    // parameter of 0.5 gates against an effective magnitude of 0.25, 0.2 against 0.04, and 0.8
    // against 0.64. Pre-Gate Cut (parameters[1]) and Post-Gate Cut (parameters[2]) are direct
    // magnitude multipliers: 1.0 leaves the level unchanged, below 1.0 attenuates. There is no
    // output clamp.

    #[test]
    fn gate_process_samples_returns_original_when_disabled() {
        let mut gate = Gate::new();
        let effect = Parameters {
            is_enabled: false,
            parameters: [0.5, 1.0, 1.0, 0.0],
        };
        let input = (0.8, -0.6);
        let expected_left = 0.8;
        let expected_right = -0.6;

        let result = gate.process_samples(input, &effect);

        assert!(
            f32s_are_equal(result.0, expected_left),
            "Left channel: Expected: {expected_left}, got: {result_left:?}",
            result_left = result.0
        );
        assert!(
            f32s_are_equal(result.1, expected_right),
            "Right channel: Expected: {expected_right}, got: {result_right:?}",
            result_right = result.1
        );
    }

    #[test]
    fn gate_process_samples_returns_original_when_threshold_is_zero() {
        let mut gate = Gate::new();
        let effect = Parameters {
            is_enabled: true,
            parameters: [0.0, 1.0, 1.0, 1.0],
        };
        let input = (0.8, -0.6);
        let expected_left = 0.8;
        let expected_right = -0.6;

        let result = gate.process_samples(input, &effect);

        assert!(
            f32s_are_equal(result.0, expected_left),
            "Left channel: Expected: {expected_left}, got: {result_left:?}",
            result_left = result.0
        );
        assert!(
            f32s_are_equal(result.1, expected_right),
            "Right channel: Expected: {expected_right}, got: {result_right:?}",
            result_right = result.1
        );
    }

    #[test]
    fn gate_process_samples_gates_both_channels_with_notch() {
        let mut gate = Gate::new();
        let effect = Parameters {
            is_enabled: true,
            parameters: [0.5, 1.0, 1.0, 1.0],
        };
        let input = (0.8, 0.2);
        let expected_left = 0.8; // 0.8 is not below the 0.25 effective threshold (0.5^2), so it passes
        let expected_right = 0.0; // 0.2 is below the threshold, and notch zeroes it

        let result = gate.process_samples(input, &effect);

        assert!(
            f32s_are_equal(result.0, expected_left),
            "Left channel: Expected: {expected_left}, got: {result_left:?}",
            result_left = result.0
        );
        assert!(
            f32s_are_equal(result.1, expected_right),
            "Right channel: Expected: {expected_right}, got: {result_right:?}",
            result_right = result.1
        );
    }

    #[test]
    fn gate_sample_passes_sample_above_threshold() {
        let sample = 0.8;
        // threshold, pre-gate cut, post-gate cut, notch
        let parameters = vec![0.5, 1.0, 1.0, 1.0];
        let expected_result = 0.8;

        let result = gate_sample(sample, &parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn gate_sample_zeroes_sample_below_threshold_with_notch() {
        let sample = 0.2;
        let parameters = vec![0.5, 1.0, 1.0, 1.0]; // notch on
        let expected_result = 0.0; // 0.2 is below the 0.25 effective threshold (0.5^2), so notch zeroes it

        let result = gate_sample(sample, &parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn gate_sample_holds_sample_below_threshold_at_threshold_without_notch() {
        let sample = 0.2;
        let parameters = vec![0.5, 1.0, 1.0, 0.0]; // notch off
        // Without notch a below-threshold sample is held at the 0.25 effective threshold (0.5^2)
        let expected_result = 0.25;

        let result = gate_sample(sample, &parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn gate_sample_zeroes_negative_sample_with_notch() {
        let sample = -0.2;
        let parameters = vec![0.5, 1.0, 1.0, 1.0]; // notch on
        let expected_result = 0.0; // Magnitude 0.2 sits inside the +/-0.25 band, so notch zeroes it

        let result = gate_sample(sample, &parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn gate_sample_passes_negative_sample_louder_than_threshold() {
        let sample = -0.8;
        let parameters = vec![0.5, 1.0, 1.0, 1.0];
        let expected_result = -0.8; // Magnitude 0.8 is outside the +/-0.25 band, so it passes through untouched

        let result = gate_sample(sample, &parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn gate_sample_handles_negative_sample_exactly_at_threshold() {
        let sample = -0.25;
        let parameters = vec![0.5, 1.0, 1.0, 1.0];
        // Mirrors the positive boundary case: the comparison is strict, so a sample whose magnitude
        // is exactly the effective threshold passes
        let expected_result = -0.25;

        let result = gate_sample(sample, &parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn gate_sample_zeroes_silence_with_notch() {
        let sample = 0.0;
        let parameters = vec![0.5, 1.0, 1.0, 1.0]; // notch on
        let expected_result = 0.0; // Silence is inside the band, so notch keeps it silent

        let result = gate_sample(sample, &parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn gate_sample_holds_silence_at_threshold_without_notch() {
        let sample = 0.0;
        let parameters = vec![0.5, 1.0, 1.0, 0.0]; // notch off
        // Silence is inside the band, so it is held at the threshold, leaving a DC offset on a
        // silent input. This is intended — the harsh edge is the effect.
        let expected_result = 0.25;

        let result = gate_sample(sample, &parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn gate_sample_holds_negative_silence_at_negative_threshold_without_notch() {
        let sample = -0.0;
        let parameters = vec![0.5, 1.0, 1.0, 0.0]; // notch off
        // Negative zero carries a sign: (-0.0).signum() is -1.0, so the held DC offset is inverted
        // relative to the +0.0 case above. Reachable whenever an upstream stage scales a negative
        // sample to zero.
        let expected_result = -0.25;

        let result = gate_sample(sample, &parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn gate_sample_holds_negative_sample_at_threshold_without_notch() {
        let sample = -0.2;
        let parameters = vec![0.5, 1.0, 1.0, 0.0]; // notch off
        let expected_result = -0.25; // Held at the effective threshold, with the input's sign reapplied

        let result = gate_sample(sample, &parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn gate_sample_handles_sample_exactly_at_threshold() {
        let sample = 0.25;
        let parameters = vec![0.5, 1.0, 1.0, 1.0];
        let expected_result = 0.25; // The comparison is strictly less-than, so the sample passes

        let result = gate_sample(sample, &parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn gate_sample_applies_pre_gate_cut() {
        let sample = 0.8;
        let parameters = vec![0.2, 0.5, 1.0, 1.0]; // Pre-gate cut is a direct multiplier, so 0.5 halves the sample
        // Cut: 0.8 * 0.5 = 0.4, still above the 0.04 effective threshold (0.2^2), so it passes
        let expected_result = 0.4;

        let result = gate_sample(sample, &parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn gate_sample_pre_gate_cut_causes_gate_to_close() {
        let sample = 0.8;
        let parameters = vec![0.8, 0.5, 1.0, 1.0]; // Cutting the level pushes the sample under the threshold
        // Cut: 0.8 * 0.5 = 0.4, now below the 0.64 effective threshold (0.8^2), so notch zeroes it
        let expected_result = 0.0;

        let result = gate_sample(sample, &parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn gate_sample_zero_pre_gate_cut_closes_gate_entirely() {
        let sample = 0.8;
        let parameters = vec![0.5, 0.0, 1.0, 1.0]; // Pre-gate cut at the bottom of its range
        let expected_result = 0.0; // Cut: 0.8 * 0.0 = 0.0, below any positive threshold, so the gate never opens

        let result = gate_sample(sample, &parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn gate_sample_applies_post_cut_to_passed_sample() {
        let sample = 0.3;
        let parameters = vec![0.2, 1.0, 0.5, 1.0]; // post-gate cut at 0.5
        let expected_result = 0.15; // Sample passes (0.3 > 0.04), then attenuated: 0.3 * 0.5 = 0.15

        let result = gate_sample(sample, &parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn gate_sample_applies_post_cut_to_negative_passed_sample() {
        let sample = -0.8;
        let parameters = vec![0.5, 1.0, 0.5, 1.0]; // post-gate cut at 0.5
        let expected_result = -0.4; // Passes the band, then attenuated with the sign reapplied: -0.8 * 0.5

        let result = gate_sample(sample, &parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn gate_sample_applies_post_cut_to_held_threshold_without_notch() {
        let sample = 0.05;
        let parameters = vec![0.3, 1.0, 0.5, 0.0]; // notch off, post-gate cut at 0.5
        // Held at the 0.09 effective threshold (0.3^2), then attenuated: 0.09 * 0.5 = 0.045
        let expected_result = 0.045;

        let result = gate_sample(sample, &parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }
}
