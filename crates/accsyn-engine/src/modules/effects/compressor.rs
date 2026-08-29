use crate::modules::effects;
use crate::modules::effects::constants::{
    MAX_RATIO, MIN_RATIO,
};
use crate::modules::effects::{AudioEffect, Parameters};
use crate::synthesizer::midi_value_converters::normal_value_to_unsigned_integer_range;

const GAIN_COEFFICIENT: f32 = 9.0;

pub struct Compressor {}

impl Compressor {
    pub fn new() -> Self {
        log::debug!(target: "synthesizer::effects::compressor", "Constructing Compressor Effect Module");

        Self {}
    }
}

impl AudioEffect for Compressor {
    fn process_samples(&mut self, samples: (f32, f32), effect: &Parameters) -> (f32, f32) {
        if !effect.is_enabled {
            return samples;
        }

        let compressed_samples = (
            compress_sample(
                samples.0,
                &effect.parameters,
            ),
            compress_sample(
                samples.1,
                &effect.parameters,
            ),
        );

        let blend_amount = effect.parameters[3];
        effects::wet_dry_blend(samples, compressed_samples, blend_amount)
    }
}

fn compress_sample(
    sample: f32,
    parameters: &[f32],
) -> f32 {
    let squared_threshold = parameters[0] * parameters[0];
    let normalized_ratio = parameters[1];
    let makeup_gain = parameters[2];

    if sample.abs() <= squared_threshold {
        return sample * GAIN_COEFFICIENT.mul_add(makeup_gain, 1.0);
    }

    let delta = sample.abs() - squared_threshold;
    let ratio = normal_value_to_unsigned_integer_range(
        normalized_ratio,
        u32::from(MIN_RATIO),
        u32::from(MAX_RATIO),
    );

    // Ratio is bounded by MIN_RATIO..MAX_RATIO (small integer range), within f32 precision (2²³ = 8_388_608)
    #[allow(clippy::cast_precision_loss)]
    let ratio_f32 = ratio as f32;
    (squared_threshold + (delta / ratio_f32)) * GAIN_COEFFICIENT.mul_add(makeup_gain, 1.0) * sample.signum()

}

#[cfg(test)]
mod tests {
    use super::*;
    use accsyn_core::math::f32s_are_equal;

    // The threshold parameter (parameters[0]) is squared before use, so a threshold of 0.5
    // engages compression at an effective magnitude of 0.25, and 0.6 at 0.36 (same convention as
    // clipper.rs). Makeup Gain (parameters[2]) is a `1.0 + GAIN_COEFFICIENT * value` multiplier
    // (0.0 -> 1x, 1.0 -> 10x), applied uniformly whether or not compression engaged - at higher
    // gain values this can make the output louder than the input even while compression is
    // actively reducing the amount above threshold, so tests isolate the two effects rather than
    // asserting "compressed" implies "quieter than input." Ratio (parameters[1]) maps to an
    // integer MIN_RATIO..=MAX_RATIO (1..=20) divisor for the amount above threshold. The
    // comparison against the effective threshold is `<=`, so a sample exactly at it takes the
    // gain-only (uncompressed) branch.

    #[test]
    fn compressor_process_samples_returns_original_when_disabled() {
        let mut compressor = Compressor::new();
        let effect = Parameters {
            is_enabled: false,
            parameters: [0.5, 0.5, 0.5, 0.0],
        };
        let input = (0.7, -0.4);

        let result = compressor.process_samples(input, &effect);

        assert!(f32s_are_equal(result.0, 0.7));
        assert!(f32s_are_equal(result.1, -0.4));
    }

    #[test]
    fn compress_sample_returns_sample_with_gain_when_below_threshold() {
        let sample = 0.2;
        let parameters = &[0.5, 0.5, 0.5, 0.0]; // squared threshold 0.25; 0.2 is below it
        let gain_factor = GAIN_COEFFICIENT.mul_add(parameters[2], 1.0); // 1.0 + 9*0.5 = 5.5
        let expected = sample * gain_factor;

        let result = compress_sample(sample, parameters);

        assert!(
            f32s_are_equal(result, expected),
            "Expected: {expected}, got: {result:?}"
        );
    }

    #[test]
    fn compress_sample_returns_sample_with_gain_when_at_threshold() {
        let parameters = &[0.5, 0.5, 0.5, 0.0];
        let squared_threshold = parameters[0] * parameters[0]; // 0.25
        let sample = squared_threshold; // exactly at the effective threshold
        let gain_factor = GAIN_COEFFICIENT.mul_add(parameters[2], 1.0);
        let expected = sample * gain_factor;

        let result = compress_sample(sample, parameters);

        assert!(
            f32s_are_equal(result, expected),
            "Expected: {expected}, got: {result:?}"
        );
    }

    #[test]
    fn compress_sample_squares_threshold_parameter() {
        let sample = 0.4;
        let parameters = &[0.6, 0.5, 0.0, 0.0];
        // A linear threshold of 0.6 would leave 0.4 in the gain-only branch (0.4 * 1.0 = 0.4).
        // Squaring gives an effective threshold of 0.36, so 0.4 engages compression instead.
        let squared_threshold = 0.36;
        let ratio_f32 = 11.0; // normalized_ratio 0.5 -> round(0.5 * 19) + MIN_RATIO(1) = 11
        let expected = squared_threshold + (sample - squared_threshold) / ratio_f32;

        let result = compress_sample(sample, parameters);

        assert!(
            f32s_are_equal(result, expected),
            "Expected: {expected}, got: {result:?}"
        );
        assert!(
            !f32s_are_equal(result, sample),
            "Threshold should not behave as if linear (uncompressed value would be {sample})"
        );
    }

    #[test]
    fn compress_sample_compresses_when_above_threshold() {
        let sample = 0.8;
        let parameters = &[0.5, 0.5, 0.0, 0.0]; // makeup gain 0 isolates the compression effect

        let result = compress_sample(sample, parameters);

        // Should be compressed (the result should be less than input)
        assert!(result.abs() < sample);
        assert!(result > 0.0); // Should maintain sign
    }

    #[test]
    fn compress_sample_handles_negative_samples_below_threshold() {
        let sample = -0.2;
        let parameters = &[0.5, 0.5, 0.5, 0.0];
        let gain_factor = GAIN_COEFFICIENT.mul_add(parameters[2], 1.0);
        let expected = sample * gain_factor;

        let result = compress_sample(sample, parameters);

        assert!(
            f32s_are_equal(result, expected),
            "Expected: {expected}, got: {result:?}"
        );
    }

    #[test]
    fn compress_sample_handles_negative_samples_above_threshold() {
        let sample = -0.8;
        let parameters = &[0.5, 0.5, 0.0, 0.0]; // makeup gain 0 isolates the compression effect

        let result = compress_sample(sample, parameters);

        // Should be compressed and maintain negative sign
        assert!(result.abs() < sample.abs());
        assert!(result < 0.0);
    }

    #[test]
    fn compress_sample_uses_ratio_in_compression() {
        let sample = 0.8;
        let low_ratio_parameters = &[0.4, 0.1, 0.5, 0.0]; // lower compression
        let high_ratio_parameters = &[0.4, 0.9, 0.5, 0.0]; // higher compression

        let result_low_ratio = compress_sample(sample, low_ratio_parameters);
        let result_high_ratio = compress_sample(sample, high_ratio_parameters);

        // Higher ratio should compress more (smaller result), even with the same makeup gain
        // applied to both
        assert!(result_high_ratio.abs() < result_low_ratio.abs());
    }

    #[test]
    fn compress_sample_applies_makeup_gain() {
        let sample = 0.02;
        let low_gain_parameters = &[0.9, 0.5, 0.2, 0.0]; // below threshold, isolates gain
        let high_gain_parameters = &[0.9, 0.5, 0.8, 0.0];

        let result_low_gain = compress_sample(sample, low_gain_parameters);
        let result_high_gain = compress_sample(sample, high_gain_parameters);

        // Higher makeup gain should produce a larger result
        assert!(result_high_gain.abs() > result_low_gain.abs());
    }

    #[test]
    fn compress_sample_preserves_sign_with_signum() {
        let parameters = &[0.3, 0.5, 0.5, 0.0];

        // Test positive sample
        let positive_result = compress_sample(0.8, parameters);
        assert!(positive_result > 0.0);

        // Test negative sample
        let negative_result = compress_sample(-0.8, parameters);
        assert!(negative_result < 0.0);
    }
}
