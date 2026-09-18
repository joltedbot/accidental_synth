use crate::modules::effects;
use crate::modules::effects::constants::{MAX_BITSHIFT_BITS, MIN_BITSHIFT_BITS};
use crate::modules::effects::{AudioEffect, Parameters};
use crate::synthesizer::midi_value_converters::normal_value_to_unsigned_integer_range;

const MAX_SAMPLE_RATE_REDUCTION: u8 = 10;

pub struct BitCrusher {
    counter: u8,
    hold: (f32, f32),
}

impl BitCrusher {
    pub fn new() -> Self {
        log::debug!(target: "synthesizer::effects::bitcrusher", "Constructing BitCrusher Effect Module");

        Self {
            counter: 0,
            hold: (0.0, 0.0),
        }
    }
}

impl AudioEffect for BitCrusher {
    fn process_samples(&mut self, samples: (f32, f32), effect: &Parameters) -> (f32, f32) {
        if !effect.is_enabled {
            return samples;
        }

        // Reduction factor's max value is constrained by the fixed constant `MAX_SAMPLE_RATE_REDUCTION` and the
        // normalized value parameter and fits well within the u8 precision and will always be positive
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let reduction_factor =
            (f32::from(MAX_SAMPLE_RATE_REDUCTION) * effect.parameters[0]).round() as u8;
        let reduced_samples = if reduction_factor == 0 {
            samples
        } else if self.counter >= reduction_factor {
            self.hold = samples;
            self.counter = 0;
            samples
        } else {
            self.counter += 1;
            self.hold
        };

        let bits = normal_value_to_unsigned_integer_range(
            1.0 - effect.parameters[1],
            MIN_BITSHIFT_BITS,
            MAX_BITSHIFT_BITS,
        );

        let bit_shifted_samples = (
            shift_sample(reduced_samples.0, bits),
            shift_sample(reduced_samples.1, bits),
        );

        let blend_amount = effect.parameters[2];
        effects::wet_dry_blend(samples, bit_shifted_samples, blend_amount)
    }
}

fn shift_sample(sample: f32, new_bit_depth: u32) -> f32 {
    // The Bit depth is at most 32, so 2^32/2 = 2^31 ≤ 2_147_483_648, within f32 precision (2²³ = 8_388_608)
    // for typical audio use (1–24 bits), values are well within safe range
    #[allow(clippy::cast_precision_loss)]
    let levels = (2_u32.pow(new_bit_depth) / 2) as f32;

    let quantized_sample = (sample.abs() * levels).floor();
    let mut bitcrushed_sample = quantized_sample / levels;

    if sample.is_sign_negative() {
        bitcrushed_sample *= -1.0;
    }

    bitcrushed_sample
}

#[cfg(test)]
mod tests {
    use super::*;
    use accsyn_core::math::f32s_are_equal;

    #[test]
    fn bitcrusher_process_samples_returns_original_when_disabled() {
        let mut bitcrusher = BitCrusher::new();
        let effect = Parameters {
            is_enabled: false,
            parameters: [0.5, 0.0, 0.0, 0.0],
        };
        let input = (0.6, -0.4);

        let result = bitcrusher.process_samples(input, &effect);

        assert!(f32s_are_equal(result.0, 0.6));
        assert!(f32s_are_equal(result.1, -0.4));
    }

    #[test]
    fn shift_sample_quantizes_positive_sample() {
        let sample = 0.5;
        let bit_depth = 4; // 2^4 / 2 = 8 levels

        let result = shift_sample(sample, bit_depth);

        // 0.5 * 8 = 4.0, floor = 4.0, 4.0 / 8 = 0.5
        assert!(f32s_are_equal(result, 0.5));
    }

    #[test]
    fn shift_sample_quantizes_negative_sample() {
        let sample = -0.5;
        let bit_depth = 4; // 2^4 / 2 = 8 levels

        let result = shift_sample(sample, bit_depth);

        // abs(-0.5) * 8 = 4.0, floor = 4.0, 4.0 / 8 = 0.5, then negated
        assert!(f32s_are_equal(result, -0.5));
    }

    #[test]
    fn shift_sample_handles_zero() {
        let sample = 0.0;
        let bit_depth = 4;

        let result = shift_sample(sample, bit_depth);

        assert!(f32s_are_equal(result, 0.0));
    }

    #[test]
    fn shift_sample_handles_min_bit_depth() {
        // 1 "bit": 2^1 / 2 = 1 level, so `floor` turns this into a hard gate at full scale.
        let bit_depth = MIN_BITSHIFT_BITS;

        // Anything below full scale floors to silence: 0.7 * 1 = 0.7, floor = 0.0, 0.0 / 1 = 0.0
        assert!(f32s_are_equal(shift_sample(0.7, bit_depth), 0.0));
        // Only a full-scale sample survives: 1.0 * 1 = 1.0, floor = 1.0, 1.0 / 1 = 1.0
        assert!(f32s_are_equal(shift_sample(1.0, bit_depth), 1.0));
    }

    #[test]
    fn shift_sample_handles_max_bit_depth() {
        let sample = 0.5;
        let bit_depth = MAX_BITSHIFT_BITS; // 12 "bits": 2^12 / 2 = 2048 levels

        let result = shift_sample(sample, bit_depth);

        // 0.5 * 2048 = 1024.0, floor = 1024.0, 1024.0 / 2048 = 0.5
        assert!(f32s_are_equal(result, 0.5));
    }

    #[test]
    fn shift_sample_quantizes_low_bit_depth() {
        let sample = 0.6;
        let bit_depth = 2; // 2^2 / 2 = 2 levels

        let result = shift_sample(sample, bit_depth);

        // 0.6 * 2 = 1.2, floor = 1.0, 1.0 / 2 = 0.5
        assert!(f32s_are_equal(result, 0.5));
    }

    #[test]
    fn shift_sample_preserves_sign_for_negative() {
        let sample = -0.7;
        let bit_depth = 3; // 2^3 / 2 = 4 levels

        let result = shift_sample(sample, bit_depth);

        // abs(-0.7) * 4 = 2.8, floor = 2.0, 2.0 / 4 = 0.5, then negated
        assert!(f32s_are_equal(result, -0.5));
    }

    #[test]
    fn shift_sample_quantizes_small_positive_value() {
        let sample = 0.1;
        let bit_depth = 3; // 2^3 / 2 = 4 levels

        let result = shift_sample(sample, bit_depth);

        // 0.1 * 4 = 0.4, floor = 0.0, 0.0 / 4 = 0.0 — sub-quantum values floor to silence
        assert!(f32s_are_equal(result, 0.0));
    }

    #[test]
    fn shift_sample_quantizes_small_negative_value() {
        let sample = -0.1;
        let bit_depth = 3; // 2^3 / 2 = 4 levels

        let result = shift_sample(sample, bit_depth);

        // abs(-0.1) * 4 = 0.4, floor = 0.0 — sub-quantum values floor to silence
        assert!(f32s_are_equal(result, 0.0));
    }
}
