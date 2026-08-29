use crate::modules::effects::{AudioEffect, Parameters};
use accsyn_core::defaults::Defaults;

const THRESHOLD_EXPONENT: f32 = 2.0;
const GAIN_COEFFICIENT: f32 = 10.0;

pub struct Clipper {}

impl Clipper {
    pub fn new() -> Self {
        log::debug!(target: "synthesizer::effects::clipper", "Constructing Clipper Effect Module");

        Self {}
    }
}

impl AudioEffect for Clipper {
    fn process_samples(&mut self, samples: (f32, f32), effect: &Parameters) -> (f32, f32) {
        if !effect.is_enabled || effect.parameters[0] == Defaults::MAX_SAMPLE_VALUE {
            return samples;
        }

        (
            clip_sample(samples.0, &effect.parameters),
            clip_sample(samples.1, &effect.parameters),
        )
    }
}

fn clip_sample(sample: f32, parameters: &[f32]) -> f32 {
    let threshold = parameters[0].powf(THRESHOLD_EXPONENT);
    let pre_gain = parameters[1];
    let post_gain = parameters[2];
    let notch_enabled = parameters[3];

    let mut boosted_sample = sample * (1.0 + (GAIN_COEFFICIENT * pre_gain.abs()));

    if boosted_sample.abs() > threshold {
        if notch_enabled > 0.0 {
            boosted_sample = 0.0;
        } else {
            boosted_sample = threshold * sample.signum();
        }
    }

    (boosted_sample * (1.0 + (GAIN_COEFFICIENT * post_gain.abs())))
        .clamp(-Defaults::MAX_SAMPLE_VALUE, Defaults::MAX_SAMPLE_VALUE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use accsyn_core::math::f32s_are_equal;

    // The threshold parameter is squared before use (THRESHOLD_EXPONENT = 2.0), so a threshold
    // parameter of 0.5 clips against an effective magnitude of 0.25, 0.6 against 0.36, and 0.9
    // against ~0.81. Pre-Clip Boost (parameters[1]) and Post-Clip Makeup Gain (parameters[2])
    // are `1.0 + GAIN_COEFFICIENT * value.abs()` multipliers, so 0.1 gives 2x and 1.0 gives 11x.
    // The final output is clamped to +/-MAX_SAMPLE_VALUE. A threshold parameter of exactly
    // MAX_SAMPLE_VALUE bypasses the effect in `process_samples`.

    #[test]
    fn clipper_process_samples_returns_original_when_disabled() {
        let mut clipper = Clipper::new();
        let effect = Parameters {
            is_enabled: false,
            parameters: [0.5, 0.0, 0.0, 0.0],
        };
        let input = (0.8, -0.6);
        let expected_left = 0.8;
        let expected_right = -0.6;

        let result = clipper.process_samples(input, &effect);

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
    fn clipper_process_samples_returns_original_when_threshold_is_max() {
        let mut clipper = Clipper::new();
        let effect = Parameters {
            is_enabled: true,
            parameters: [1.0, 0.5, 0.5, 0.0],
        };
        let input = (0.8, -0.6);
        let expected_left = 0.8;
        let expected_right = -0.6;

        let result = clipper.process_samples(input, &effect);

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
    fn clip_sample_passes_sample_below_threshold() {
        let sample = 0.2;
        // threshold, pre-clip boost, post-clip makeup gain, notch
        let parameters = &[0.5, 0.0, 0.0, 0.0];
        let expected_result = 0.2; // 0.2 is below the 0.25 effective threshold (0.5^2)

        let result = clip_sample(sample, parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn clip_sample_clips_sample_above_threshold_without_notch() {
        let sample = 0.8;
        let parameters = &[0.5, 0.0, 0.0, 0.0];
        let expected_result = 0.25; // 0.8 exceeds the 0.25 effective threshold (0.5^2), so it is clipped to it

        let result = clip_sample(sample, parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn clip_sample_clips_negative_sample_above_threshold_without_notch() {
        let sample = -0.8;
        let parameters = &[0.5, 0.0, 0.0, 0.0];
        let expected_result = -0.25; // Clipped to the effective threshold with the sign preserved

        let result = clip_sample(sample, parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn clip_sample_zeroes_sample_above_threshold_with_notch() {
        let sample = 0.8;
        let parameters = &[0.5, 0.0, 0.0, 1.0]; // notch on
        let expected_result = 0.0; // Above the 0.25 effective threshold, and notch zeroes it

        let result = clip_sample(sample, parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn clip_sample_zeroes_negative_sample_above_threshold_with_notch() {
        let sample = -0.8;
        let parameters = &[0.5, 0.0, 0.0, 1.0]; // notch on
        let expected_result = 0.0;

        let result = clip_sample(sample, parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn clip_sample_handles_sample_exactly_at_threshold() {
        let sample = 0.25;
        let parameters = &[0.5, 0.0, 0.0, 0.0];
        // The comparison is strictly greater-than, so a sample exactly at the 0.25 effective
        // threshold (0.5^2) passes untouched
        let expected_result = 0.25;

        let result = clip_sample(sample, parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn clip_sample_squares_threshold_parameter() {
        let sample = 0.4;
        let parameters = &[0.6, 0.0, 0.0, 0.0];
        // A linear threshold of 0.6 would pass 0.4 untouched; squaring gives an effective
        // threshold of 0.36, so the sample is clipped to it instead
        let expected_result = 0.36;

        let result = clip_sample(sample, parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn clip_sample_applies_pre_clip_boost() {
        let sample = 0.02;
        let parameters = &[0.9, 0.1, 0.0, 0.0]; // pre-clip boost 0.1 -> 1.0 + 10 * 0.1 = 2x
        // Boosted: 0.02 * 2.0 = 0.04, still below the ~0.81 effective threshold (0.9^2), so it passes
        let expected_result = 0.04;

        let result = clip_sample(sample, parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn clip_sample_applies_post_clip_makeup_gain() {
        let sample = 0.02;
        let parameters = &[0.9, 0.0, 0.1, 0.0]; // post-clip makeup gain 0.1 -> 2x
        // Sample passes (0.02 < ~0.81), then boosted: 0.02 * 2.0 = 0.04
        let expected_result = 0.04;

        let result = clip_sample(sample, parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn clip_sample_clamps_output_to_max_sample_value() {
        let sample = 0.2;
        let parameters = &[0.9, 0.0, 1.0, 0.0]; // post-clip makeup gain 1.0 -> 11x
        // Sample passes (0.2 < ~0.81), then boosted: 0.2 * 11.0 = 2.2, clamped to MAX_SAMPLE_VALUE (1.0)
        let expected_result = 1.0;

        let result = clip_sample(sample, parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn clip_sample_clamps_negative_output_to_min_sample_value() {
        let sample = -0.2;
        let parameters = &[0.9, 0.0, 1.0, 0.0]; // post-clip makeup gain 1.0 -> 11x
        // Sample passes, then boosted: -0.2 * 11.0 = -2.2, clamped to -MAX_SAMPLE_VALUE (-1.0)
        let expected_result = -1.0;

        let result = clip_sample(sample, parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn clip_sample_handles_negative_pre_clip_boost() {
        let sample = 0.02;
        let parameters = &[0.9, -0.1, 0.0, 0.0]; // abs() = 0.1, so still 2x
        let expected_result = 0.04; // Boosted: 0.02 * 2.0 = 0.04, below the effective threshold

        let result = clip_sample(sample, parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }

    #[test]
    fn clip_sample_handles_negative_post_clip_makeup_gain() {
        let sample = 0.02;
        let parameters = &[0.9, 0.0, -0.1, 0.0]; // abs() = 0.1, so still 2x
        let expected_result = 0.04; // Sample passes, then boosted: 0.02 * 2.0 = 0.04

        let result = clip_sample(sample, parameters);

        assert!(
            f32s_are_equal(result, expected_result),
            "Expected: {expected_result}, got: {result:?}"
        );
    }
}
