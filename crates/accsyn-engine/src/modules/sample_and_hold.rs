const HIGH_THRESHOLD_BASE: f32 = 0.997;
const LOW_THRESHOLD_BASE: f32 = 0.003;
const NOISE_TRIGGER_RANGE: f32 = 0.03;

/// Sample and Hold Random modulation
#[derive(Debug, Default)]
pub struct SampleAndHold {
    buffer: f32,
    previous: f32,
    range: f32,
}

impl SampleAndHold {
    #[must_use]
    /// Construct a new Sample and Hold modulation source
    pub fn new() -> Self {
        Self {
            buffer: 0.0,
            previous: 0.0,
            range: 0.0,
        }
    }

    /// Generate the next modulation value from held sampled value
    pub fn generate(&mut self, source_value: f32) -> f32 {
        let clock = generate_random_clock_sample();

        if self.trigger_from_noise_clock(clock) {
            self.buffer = source_value;
        }

        self.previous = clock;
        self.buffer
    }

    /// Set the range of speed (range of threshold values) of the random noise based clock source
    pub fn set_speed(&mut self, speed: f32) {
        self.range = (1.0 - speed) * NOISE_TRIGGER_RANGE;
    }

    fn trigger_from_noise_clock(&mut self, clock: f32) -> bool {
        if clock > HIGH_THRESHOLD_BASE - self.range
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
