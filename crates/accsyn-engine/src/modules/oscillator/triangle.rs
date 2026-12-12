use super::{WaveShape, poly_blamp};
use crate::modules::oscillator::constants::{
    DEFAULT_X_COORDINATE, DEFAULT_X_INCREMENT, RADS_PER_CYCLE,
};
use crate::modules::oscillator::generate_wave_trait::GenerateWave;
use accsyn_core::casting::f64_to_f32_clamped;
use std::f64::consts::PI;

/// Triangle wave oscillator using arcsine shaping.
pub struct Triangle {
    shape: WaveShape,
    x_coordinate: f64,
    sample_rate: u32,
    phase: Option<f64>,
    shape_modulation_amount: f64,
}

impl Triangle {
    pub(crate) fn new(sample_rate: u32) -> Self {
        log::debug!(target: "synth::oscillator", shape = "Triangle"; "Constructing wave generator");
        let x_coordinate = DEFAULT_X_COORDINATE;

        Self {
            shape: WaveShape::Triangle,
            x_coordinate,
            sample_rate,
            phase: None,
            shape_modulation_amount: 0.0,
        }
    }
}

impl GenerateWave for Triangle {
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

        if let Some(phase) = self.phase {
            self.x_coordinate = (phase / RADS_PER_CYCLE) * period;
            self.phase = None;
        }

        let normalized_x_increment = new_x_increment / period;
        let normalized_x_coordinate = (self.x_coordinate / period).rem_euclid(1.0);

        let modulated_y_coefficient = 2.0
            * (1.0 + (f64::from(modulation2.unwrap_or_default()) * self.shape_modulation_amount));

        let mut y_coordinate = modulated_y_coefficient / PI
            * (tone_frequency_f64 * RADS_PER_CYCLE * (self.x_coordinate / sample_rate_f64))
                .sin()
                .asin();

        let scale = 4.0 * normalized_x_increment;
        y_coordinate -= scale
            * poly_blamp(
                (normalized_x_coordinate - 0.25).rem_euclid(1.0),
                normalized_x_increment,
            );
        y_coordinate += scale
            * poly_blamp(
                (normalized_x_coordinate - 0.75).rem_euclid(1.0),
                normalized_x_increment,
            );

        self.x_coordinate += new_x_increment;

        if tone_frequency > 0.0 && self.x_coordinate >= period {
            self.x_coordinate -= period;
        }
        f64_to_f32_clamped(y_coordinate)
    }

    fn set_shape_parameter1(&mut self, parameter: f32) {
        self.shape_modulation_amount = f64::from(parameter);
    }

    fn set_shape_parameter2(&mut self, _parameter: f32) {}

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
