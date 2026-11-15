use super::constants::{
    DEFAULT_PULSE_WIDTH_ADJUSTMENT, DEFAULT_X_COORDINATE, DEFAULT_X_INCREMENT, MINIMUM_PULSE_WIDTH,
    NORMALIZED_X_COORD_ZERO_POINT, PULSE_WIDTH_RANGE, RADS_PER_CYCLE,
};
use super::{WaveShape, poly_blep};
use crate::modules::oscillator::generate_wave_trait::GenerateWave;
use accsyn_core::casting::f64_to_f32_clamped;

/// Pulse wave oscillator with variable duty cycle (pulse width).
pub struct Pulse {
    shape: WaveShape,
    x_coordinate: f64,
    sample_rate: u32,
    width: f64,
    pwm_amount: f64,
    phase: Option<f64>,
}

impl Pulse {
    pub(crate) fn new(sample_rate: u32) -> Self {
        log::debug!(target: "synth::oscillator", shape = "Pulse"; "Constructing wave generator");
        let x_coordinate = DEFAULT_X_COORDINATE;

        Self {
            shape: WaveShape::Pulse,
            x_coordinate,
            sample_rate,
            width: DEFAULT_PULSE_WIDTH_ADJUSTMENT,
            pwm_amount: 0.0,
            phase: None,
        }
    }
}

impl GenerateWave for Pulse {
    fn next_sample(
        &mut self,
        tone_frequency: f32,
        modulation1: Option<f32>,
        modulation2: Option<f32>,
    ) -> f32 {
        let sample_rate_f64 = f64::from(self.sample_rate);
        let tone_frequency_f64 = f64::from(tone_frequency);
        let period = sample_rate_f64 / tone_frequency_f64;
        let new_x_increment = DEFAULT_X_INCREMENT * f64::from(modulation1.unwrap_or(1.0));
        let normalized_x_increment = new_x_increment / period;

        let duty_cycle = (duty_cycle_from_width(self.width)
            + (f64::from(modulation2.unwrap_or(0.0)) * self.pwm_amount))
            .clamp(-1.0, 1.0);

        if let Some(phase) = self.phase {
            self.x_coordinate = (phase / RADS_PER_CYCLE) * period;
            self.phase = None;
        }

        let normalized_x_coordinate = (self.x_coordinate / period).rem_euclid(1.0);

        let mut y_coordinate = if normalized_x_coordinate
            < NORMALIZED_X_COORD_ZERO_POINT.mul_add(duty_cycle, NORMALIZED_X_COORD_ZERO_POINT)
        {
            1.0
        } else {
            -1.0
        };

        y_coordinate += poly_blep(normalized_x_coordinate, normalized_x_increment);
        y_coordinate -= poly_blep(
            (normalized_x_coordinate
                - NORMALIZED_X_COORD_ZERO_POINT.mul_add(duty_cycle, NORMALIZED_X_COORD_ZERO_POINT))
            .rem_euclid(1.0),
            normalized_x_increment,
        );

        self.x_coordinate += new_x_increment;

        if tone_frequency_f64 > 0.0 && self.x_coordinate >= period {
            self.x_coordinate -= period;
        }

        f64_to_f32_clamped(y_coordinate)
    }

    fn set_shape_parameter1(&mut self, parameter: f32) {
        self.width = f64::from(parameter);
    }

    fn set_shape_parameter2(&mut self, parameter: f32) {
        self.pwm_amount = f64::from(parameter);
    }
    fn set_shape_parameter3(&mut self, _parameter: f32) {}

    fn set_phase(&mut self, phase: f32) {
        self.phase = Some(f64::from(phase));
    }

    fn shape(&self) -> WaveShape {
        self.shape
    }

    fn reset(&mut self) {
        self.x_coordinate = DEFAULT_X_COORDINATE;
    }
}

fn duty_cycle_from_width(width: f64) -> f64 {
    width.mul_add(PULSE_WIDTH_RANGE, MINIMUM_PULSE_WIDTH)
}

#[cfg(test)]
mod tests {
    use super::*;
    use accsyn_core::math::f32s_are_equal;

    const SAMPLE_RATE: u32 = 44_100;

    fn samples_for_one_period(pulse: &mut Pulse, frequency: f32) -> Vec<f32> {
        // Post-ceil, non-negative and well within usize range for any realistic test frequency; no matching casting.rs helper for f64->usize
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let period_samples = (f64::from(SAMPLE_RATE) / f64::from(frequency)).ceil() as usize;
        (0..period_samples)
            .map(|_| pulse.next_sample(frequency, None, None))
            .collect()
    }

    #[test]
    fn duty_cycle_from_width_maps_zero_to_minimum_pulse_width() {
        let actual = f64_to_f32_clamped(duty_cycle_from_width(0.0));
        let expected = f64_to_f32_clamped(MINIMUM_PULSE_WIDTH);
        assert!(
            f32s_are_equal(actual, expected),
            "Expected: {expected}, got: {actual:?}"
        );
    }

    #[test]
    fn duty_cycle_from_width_maps_half_to_zero() {
        let actual = f64_to_f32_clamped(duty_cycle_from_width(0.5));
        let expected = 0.0_f32;
        assert!(
            f32s_are_equal(actual, expected),
            "Expected: {expected}, got: {actual:?}"
        );
    }

    #[test]
    fn duty_cycle_from_width_maps_one_to_maximum_positive_swing() {
        let actual = f64_to_f32_clamped(duty_cycle_from_width(1.0));
        let expected = f64_to_f32_clamped(MINIMUM_PULSE_WIDTH + PULSE_WIDTH_RANGE);
        assert!(
            f32s_are_equal(actual, expected),
            "Expected: {expected}, got: {actual:?}"
        );
    }

    #[test]
    fn zero_percent_duty_cycle_width_produces_constant_low_output_with_no_blep_residue() {
        let mut pulse = Pulse::new(SAMPLE_RATE);
        pulse.set_shape_parameter1(0.0);

        for sample in samples_for_one_period(&mut pulse, 440.0) {
            assert!(
                f32s_are_equal(sample, -1.0),
                "Expected: -1, got: {sample:?}"
            );
        }
    }

    #[test]
    fn hundred_percent_duty_cycle_width_produces_constant_high_output_with_no_blep_residue() {
        let mut pulse = Pulse::new(SAMPLE_RATE);
        pulse.set_shape_parameter1(1.0);

        for sample in samples_for_one_period(&mut pulse, 440.0) {
            assert!(f32s_are_equal(sample, 1.0), "Expected: 1, got: {sample:?}");
        }
    }

    #[test]
    fn default_width_produces_square_wave_with_active_blep_smoothing_at_edges() {
        let mut pulse = Pulse::new(SAMPLE_RATE);
        pulse.set_shape_parameter1(0.5);

        let samples = samples_for_one_period(&mut pulse, 440.0);

        let saw_smoothed_sample = samples.iter().any(|&sample| sample.abs() < 0.99);
        assert!(
            saw_smoothed_sample,
            "Expected at least one blep-smoothed sample, got: {samples:?}"
        );

        let saw_high = samples.iter().any(|&sample| f32s_are_equal(sample, 1.0));
        let saw_low = samples.iter().any(|&sample| f32s_are_equal(sample, -1.0));
        assert!(
            saw_high && saw_low,
            "Expected both plateau levels, got: {samples:?}"
        );
    }

    #[test]
    fn narrow_widths_at_high_frequency_stay_finite_and_bounded() {
        let near_nyquist_frequency = f64::from(SAMPLE_RATE) / 2.5;
        for width in [0.0, 0.01, 0.02, 0.05, 0.95, 0.98, 0.99, 1.0] {
            let mut pulse = Pulse::new(SAMPLE_RATE);
            pulse.set_shape_parameter1(width);

            for _ in 0..(SAMPLE_RATE as usize / 10) {
                let sample =
                    pulse.next_sample(f64_to_f32_clamped(near_nyquist_frequency), None, None);
                assert!(
                    sample.is_finite(),
                    "width={width} produced non-finite sample: {sample:?}"
                );
                assert!(
                    sample.abs() <= 1.01,
                    "width={width} produced out-of-range sample: {sample:?}"
                );
            }
        }
    }
}
