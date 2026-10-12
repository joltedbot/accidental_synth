use crate::modules::edge_detector::EdgeDetector;

const HIGH_THRESHOLD_BASE: f32 = 0.996;
const LOW_THRESHOLD_BASE: f32 = 0.004;
const NOISE_TRIGGER_RANGE: f32 = 0.04;

/// Sample and Hold Random modulation
#[derive(Debug, Default)]
pub struct SampleAndHold {
    buffer: f32,
    previous: f32,
    range: f32,
    edge_detector: EdgeDetector,
    noise_mode: bool,
}

impl SampleAndHold {
    #[must_use]
    /// Construct a new Sample and Hold modulation source
    pub fn new() -> Self {
        Self {
            buffer: 0.0,
            previous: 0.0,
            range: 0.0,
            noise_mode: false,
            edge_detector: EdgeDetector {
                is_above_threshold: false,
                threshold: 0.0,
                hysteresis: 0.005,
            },
        }
    }

    /// Generate the next modulation value from held sampled value
    pub fn generate(&mut self, input_value: f32, mut clock: f32) -> f32 {
        let is_triggered = if self.noise_mode {
            clock = generate_random_clock_sample();
            self.trigger_from_noise(clock)
        } else {
            self.edge_detector.process(clock)
        };

        if is_triggered {
            self.buffer = input_value;
        }

        self.previous = clock;
        self.buffer
    }

    /// Set the range of speed (range of threshold values) of the random noise based clock source
    pub fn set_speed(&mut self, speed: f32) {
        self.range = (1.0 - speed) * NOISE_TRIGGER_RANGE;
    }

    /// Enabled Noise Clock Mode
    pub fn enable_noise_clock_mode(&mut self, is_enabled: bool) {
        self.noise_mode = is_enabled;
    }

    fn trigger_from_noise(&mut self, noise: f32) -> bool {
        if noise > HIGH_THRESHOLD_BASE - self.range
            && self.previous <= LOW_THRESHOLD_BASE + self.range
        {
            return true;
        }
        false
    }
}

fn generate_random_clock_sample() -> f32 {
    rand::random_range(0.0..=1.0)
}
