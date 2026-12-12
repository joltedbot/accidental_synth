use super::constants::{DEFAULT_PHASE, MAX_PHASE, MIN_PHASE, RADS_PER_CYCLE};
use super::{WaveShape, poly_blamp};
use crate::modules::oscillator::generate_wave_trait::GenerateWave;
use accsyn_core::casting::f64_to_f32_clamped;
use std::f64::consts::PI;

/// Sine wave oscillator using phase accumulation.
pub struct PhaseDistortionEven {
    shape: WaveShape,
    phase: f64,
    phase_coefficient: f64,
    shape_modulation_amount: f64,
}

impl PhaseDistortionEven {
    pub(crate) fn new(sample_rate: u32) -> Self {
        log::debug!(target: "synth::oscillator", shape = "Phase Distortion Even"; "Constructing wave generator");
        let phase = DEFAULT_PHASE;
        let seconds_per_sample = 1.0 / f64::from(sample_rate);
        let phase_increment = RADS_PER_CYCLE * seconds_per_sample;

        Self {
            shape: WaveShape::PhaseDistortionEven,
            phase,
            phase_coefficient: phase_increment,
            shape_modulation_amount: 0.0,
        }
    }
}
impl GenerateWave for PhaseDistortionEven {
    fn next_sample(
        &mut self,
        tone_frequency: f32,
        modulation1: Option<f32>,
        modulation2: Option<f32>,
    ) -> f32 {
        let modulated_y_coefficient = 2.0
            * (1.0 + (f64::from(modulation2.unwrap_or_default()) * self.shape_modulation_amount));
        let triangle_sample = modulated_y_coefficient / PI * self.phase.sin().asin();
        let mut new_sample = (triangle_sample * self.phase).cos();
        let new_frequency = tone_frequency * modulation1.unwrap_or(1.0);

        let normalized_x_coordinate = (self.phase / RADS_PER_CYCLE).rem_euclid(1.0);
        let normalized_x_increment =
            (self.phase_coefficient * f64::from(new_frequency)) / RADS_PER_CYCLE;

        new_sample = (2.0 * PI * normalized_x_increment).mul_add(
            poly_blamp(
                (normalized_x_coordinate - 0.25).rem_euclid(1.0),
                normalized_x_increment,
            ),
            new_sample,
        );
        new_sample = (6.0 * PI * normalized_x_increment).mul_add(
            -poly_blamp(
                (normalized_x_coordinate - 0.75).rem_euclid(1.0),
                normalized_x_increment,
            ),
            new_sample,
        );

        self.phase = self
            .phase_coefficient
            .mul_add(f64::from(new_frequency), self.phase);

        if self.phase >= RADS_PER_CYCLE {
            self.phase -= RADS_PER_CYCLE;
        }

        f64_to_f32_clamped(new_sample)
    }

    fn set_shape_parameter1(&mut self, parameter: f32) {
        self.shape_modulation_amount = f64::from(parameter);
    }
    fn set_shape_parameter2(&mut self, _parameter: f32) {}
    fn set_shape_parameter3(&mut self, _parameter: f32) {}

    fn set_phase(&mut self, phase: f32) {
        let internal_phase = f64::from(phase);
        self.phase = RADS_PER_CYCLE * internal_phase.clamp(MIN_PHASE, MAX_PHASE);
    }

    fn shape(&self) -> WaveShape {
        self.shape
    }

    fn reset(&mut self) {
        self.phase = DEFAULT_PHASE;
    }
}
