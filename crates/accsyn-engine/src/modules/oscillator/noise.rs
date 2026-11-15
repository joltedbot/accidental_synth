use super::WaveShape;
use crate::modules::oscillator::generate_wave_trait::GenerateWave;

/// White noise generator producing random samples in the [-1, 1] range.
pub struct Noise {
    shape: WaveShape,
}

impl Default for Noise {
    fn default() -> Self {
        Self::new()
    }
}

impl Noise {
    pub(crate) fn new() -> Self {
        log::debug!(target: "synth::oscillator", shape = "Noise"; "Constructing wave generator");
        Self {
            shape: WaveShape::Noise,
        }
    }
}

impl GenerateWave for Noise {
    fn next_sample(
        &mut self,
        tone_frequency: f32,
        modulation1: Option<f32>,
        _modulation2: Option<f32>,
    ) -> f32 {
        if tone_frequency == 0.0 {
            return 0.0;
        }
        rand::random_range(-1.0..=1.0) * modulation1.unwrap_or(1.0)
    }

    fn set_shape_parameter1(&mut self, _parameter: f32) {}

    fn set_shape_parameter2(&mut self, _parameter: f32) {}

    fn set_shape_parameter3(&mut self, _parameter: f32) {}

    fn set_phase(&mut self, _phase: f32) {}

    fn shape(&self) -> WaveShape {
        self.shape
    }

    fn reset(&mut self) {}
}
