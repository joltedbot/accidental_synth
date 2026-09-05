use crate::modules::effects::{AudioEffect, Parameters, wet_dry_blend};
use crate::modules::lfo::Lfo;
use crate::modules::oscillator::WaveShape;
use crate::modules::phase_shift_all_pass::PhaseShiftAllPass;

use accsyn_core::math::{
    EXPONENTIAL_PHASER_COEFFICIENT, exponential_curve_from_normal_value_and_coefficient,
};

const ALL_PASS_DRY_MIX_RATIO: f32 = 0.5;

pub struct Phaser {
    stages: [PhaseShiftAllPass; 6],
    lfo: Lfo,
}

impl Phaser {
    pub fn new(sample_rate: u32) -> Self {
        let stage1 = PhaseShiftAllPass::new(sample_rate);
        let stage2 = PhaseShiftAllPass::new(sample_rate);
        let stage3 = PhaseShiftAllPass::new(sample_rate);
        let stage4 = PhaseShiftAllPass::new(sample_rate);
        let stage5 = PhaseShiftAllPass::new(sample_rate);
        let stage6 = PhaseShiftAllPass::new(sample_rate);

        let mut lfo = Lfo::new(sample_rate);
        lfo.set_frequency(0.5);
        lfo.set_wave_shape(WaveShape::Triangle as u8);

        Self {
            stages: [stage1, stage2, stage3, stage4, stage5, stage6],
            lfo,
        }
    }
}

impl AudioEffect for Phaser {
    fn process_samples(&mut self, samples: (f32, f32), effect: &Parameters) -> (f32, f32) {
        if !effect.is_enabled {
            return samples;
        }

        let rate = calculate_rate(effect.parameters[0]);

        self.lfo.set_frequency(rate);
        let lfo_value = self.lfo.generate(None);

        let (mut left, mut right) = self.stages[0].process(samples, lfo_value);
        (left, right) = self.stages[1].process((left, right), lfo_value);
        (left, right) = self.stages[2].process((left, right), lfo_value);
        (left, right) = self.stages[3].process((left, right), lfo_value);
        (left, right) = self.stages[4].process((left, right), lfo_value);
        (left, right) = self.stages[5].process((left, right), lfo_value);

        let blend_amount = effect.parameters[1];
        let phased_samples = wet_dry_blend(samples, (left, right), ALL_PASS_DRY_MIX_RATIO);
        wet_dry_blend(samples, phased_samples, blend_amount)
    }
}

fn calculate_rate(normal_value: f32) -> f32 {
    exponential_curve_from_normal_value_and_coefficient(
        normal_value,
        EXPONENTIAL_PHASER_COEFFICIENT,
    ) / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use accsyn_core::math::f32s_are_equal;

    #[test]
    fn phaser_process_samples_returns_original_when_disabled() {
        let sample_rate = 48_000;
        let mut phaser = Phaser::new(sample_rate);
        let effect = Parameters {
            is_enabled: false,
            parameters: [0.5, 0.5, 0.0, 0.0],
        };
        let input = (0.7, -0.4);

        let result = phaser.process_samples(input, &effect);

        assert!(f32s_are_equal(result.0, 0.7));
        assert!(f32s_are_equal(result.1, -0.4));
    }

    #[test]
    fn phaser_process_samples_returns_original_when_blend_is_zero() {
        let sample_rate = 48_000;
        let mut phaser = Phaser::new(sample_rate);
        let effect = Parameters {
            is_enabled: true,
            parameters: [0.5, 0.0, 0.0, 0.0],
        };
        let input = (0.7, -0.4);

        // blend_amount of 0.0 collapses the final wet/dry blend back to the dry signal,
        // regardless of what the all-pass stages produced.
        let result = phaser.process_samples(input, &effect);

        assert!(f32s_are_equal(result.0, 0.7));
        assert!(f32s_are_equal(result.1, -0.4));
    }

    #[test]
    fn phaser_process_samples_changes_output_when_enabled_with_full_blend() {
        let sample_rate = 48_000;
        let mut phaser = Phaser::new(sample_rate);
        let effect = Parameters {
            is_enabled: true,
            parameters: [0.5, 1.0, 0.0, 0.0],
        };
        let input = (0.7, -0.4);

        let result = phaser.process_samples(input, &effect);

        assert!(
            !f32s_are_equal(result.0, input.0) || !f32s_are_equal(result.1, input.1),
            "Expected the all-pass stages to alter the signal, but got the original input back: {result:?}"
        );
    }

    #[test]
    fn phaser_process_samples_output_evolves_over_time_due_to_lfo_sweep() {
        let sample_rate = 48_000;
        let mut phaser = Phaser::new(sample_rate);
        let effect = Parameters {
            is_enabled: true,
            parameters: [0.5, 1.0, 0.0, 0.0],
        };
        let input = (0.3, -0.2);

        let first_result = phaser.process_samples(input, &effect);
        let mut later_result = first_result;
        // At rate 0.5 (~0.28Hz LFO) and 48kHz, one full sweep takes ~170,000 samples;
        // 5,000 samples gives a comfortably large, non-flaky phase shift to assert on.
        for _ in 0..5_000 {
            later_result = phaser.process_samples(input, &effect);
        }

        assert!(
            !f32s_are_equal(first_result.0, later_result.0)
                || !f32s_are_equal(first_result.1, later_result.1),
            "Expected the LFO sweep to move the phaser's response over time, but the output stayed the same: {first_result:?}"
        );
    }

    #[test]
    fn calculate_rate_computes_expected_values_for_known_inputs() {
        let expected_min = 0.01;
        let result_min = calculate_rate(0.0);
        assert!(
            f32s_are_equal(result_min, expected_min),
            "Expected {expected_min}, got {result_min}"
        );

        let expected_middle = 0.282_842_73;
        let result_middle = calculate_rate(0.5);
        assert!(
            f32s_are_equal(result_middle, expected_middle),
            "Expected {expected_middle}, got {result_middle}"
        );

        let expected_max = 8.000_001;
        let result_max = calculate_rate(1.0);
        assert!(
            f32s_are_equal(result_max, expected_max),
            "Expected {expected_max}, got {result_max}"
        );
    }
}
