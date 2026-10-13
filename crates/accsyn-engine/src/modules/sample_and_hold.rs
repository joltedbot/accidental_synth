use crate::modules::edge_detector::EdgeDetector;
use crate::modules::mod_matrix::SourcePolarity;
use crate::modules::mod_matrix::SourcePolarity::{BiPolar, UniPolar};

const HIGH_THRESHOLD_BASE: f32 = 0.996;
const LOW_THRESHOLD_BASE: f32 = 0.004;
const NOISE_TRIGGER_RANGE: f32 = 0.04;

/// Sample and Hold Random modulation
#[derive(Debug, Default)]
pub struct SampleAndHold {
    buffer: f32,
    previous: f32,
    range: f32,
    bipolar_edge_detector: EdgeDetector,
    unipolar_edge_detector: EdgeDetector,
    clock_source_polarity: SourcePolarity,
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
            clock_source_polarity: BiPolar,
            bipolar_edge_detector: EdgeDetector {
                is_above_threshold: false,
                threshold: 0.0,
                hysteresis: 0.005,
            },
            unipolar_edge_detector: EdgeDetector {
                is_above_threshold: false,
                threshold: 0.5,
                hysteresis: 0.0025,
            },
        }
    }

    /// Generate the next modulation value from held sampled value
    pub fn generate(&mut self, input_value: f32, clock: f32) -> f32 {
        let is_triggered = if self.noise_mode {
            self.trigger_from_noise(clock)
        } else if self.clock_source_polarity == BiPolar {
            self.bipolar_edge_detector.process(clock)
        } else if self.clock_source_polarity == UniPolar {
            self.unipolar_edge_detector.process(clock)
        } else {
            true
        };

        if is_triggered {
            self.buffer = input_value;
        }

        self.previous = clock;
        self.buffer
    }

    /// Set the range of speed (range of threshold values) of the random noise based clock source
    pub fn set_speed(&mut self, speed: f32) {
        self.range = speed * NOISE_TRIGGER_RANGE;
    }

    /// Enabled Noise Clock Mode
    pub fn enable_noise_clock_mode(&mut self, is_enabled: bool) {
        self.noise_mode = is_enabled;
    }

    /// Set the polarity of the clock source. Used to determine the edge trigger conditions
    pub fn set_clock_source_polarity(&mut self, polarity: SourcePolarity) {
        self.clock_source_polarity = polarity;
    }

    fn trigger_from_noise(&mut self, noise: f32) -> bool {
        if noise.abs() > HIGH_THRESHOLD_BASE - self.range
            && self.previous.abs() <= LOW_THRESHOLD_BASE + self.range
        {
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use accsyn_core::math::f32s_are_equal;

    fn assert_f32_eq(actual: f32, expected: f32) {
        assert!(
            f32s_are_equal(actual, expected),
            "Expected: {expected}, got: {actual}"
        );
    }

    #[test]
    fn test_new_outputs_zero_before_any_trigger() {
        let mut sample_and_hold = SampleAndHold::new();

        let actual = sample_and_hold.generate(0.8, 0.0);

        assert_f32_eq(actual, 0.0);
    }

    #[test]
    fn test_clock_rising_edge_captures_input() {
        let mut sample_and_hold = SampleAndHold::new();
        sample_and_hold.generate(0.3, 0.0);

        let actual = sample_and_hold.generate(0.3, 1.0);

        assert_f32_eq(actual, 0.3);
    }

    #[test]
    fn test_value_is_held_while_clock_stays_high() {
        let mut sample_and_hold = SampleAndHold::new();
        sample_and_hold.generate(0.3, 1.0);

        let actual = sample_and_hold.generate(0.9, 1.0);

        let expected = 0.3;
        assert_f32_eq(actual, expected);
    }

    #[test]
    fn test_value_is_held_while_clock_is_low() {
        let mut sample_and_hold = SampleAndHold::new();
        sample_and_hold.generate(0.3, 1.0);
        sample_and_hold.generate(0.9, 0.0);

        let actual = sample_and_hold.generate(0.9, 0.0);

        let expected = 0.3;
        assert_f32_eq(actual, expected);
    }

    #[test]
    fn test_second_rising_edge_captures_new_input() {
        let mut sample_and_hold = SampleAndHold::new();
        sample_and_hold.generate(0.3, 1.0);
        // Must fall below threshold - hysteresis (-0.005) to re-arm the detector
        sample_and_hold.generate(0.3, -1.0);

        let actual = sample_and_hold.generate(-0.6, 1.0);

        let expected = -0.6;
        assert_f32_eq(actual, expected);
    }

    #[test]
    fn test_set_speed_scales_noise_range() {
        let mut sample_and_hold = SampleAndHold::new();

        sample_and_hold.set_speed(0.5);

        let expected = 0.5 * NOISE_TRIGGER_RANGE;
        assert_f32_eq(sample_and_hold.range, expected);
    }

    #[test]
    fn test_enable_noise_clock_mode_toggles() {
        let mut sample_and_hold = SampleAndHold::new();

        sample_and_hold.enable_noise_clock_mode(true);
        assert!(sample_and_hold.noise_mode);

        sample_and_hold.enable_noise_clock_mode(false);
        assert!(!sample_and_hold.noise_mode);
    }

    #[test]
    fn test_trigger_from_noise_high_noise_after_low_previous() {
        let mut sample_and_hold = SampleAndHold::new();
        sample_and_hold.previous = 0.0;

        assert!(sample_and_hold.trigger_from_noise(0.999));
    }

    #[test]
    fn test_trigger_from_noise_requires_high_noise() {
        let mut sample_and_hold = SampleAndHold::new();
        sample_and_hold.previous = 0.0;

        assert!(!sample_and_hold.trigger_from_noise(0.9));
    }

    #[test]
    fn test_trigger_from_noise_requires_low_previous() {
        let mut sample_and_hold = SampleAndHold::new();
        sample_and_hold.previous = 0.5;

        assert!(!sample_and_hold.trigger_from_noise(0.999));
    }

    #[test]
    fn test_trigger_from_noise_speed_widens_thresholds() {
        let mut sample_and_hold = SampleAndHold::new();
        sample_and_hold.previous = 0.03;
        let noise = 0.97;
        assert!(
            !sample_and_hold.trigger_from_noise(noise),
            "Slowest speed should reject these values"
        );

        sample_and_hold.set_speed(1.0);

        assert!(
            sample_and_hold.trigger_from_noise(noise),
            "Fastest speed should accept these values"
        );
    }

    #[test]
    fn test_noise_mode_triggers_from_supplied_clock() {
        let mut sample_and_hold = SampleAndHold::new();
        sample_and_hold.enable_noise_clock_mode(true);
        sample_and_hold.generate(1.0, 0.0);

        let actual = sample_and_hold.generate(1.0, 0.999);

        assert_f32_eq(actual, 1.0);
    }

    #[test]
    fn test_noise_mode_holds_when_clock_is_mid_range() {
        let mut sample_and_hold = SampleAndHold::new();
        sample_and_hold.enable_noise_clock_mode(true);

        let actual = sample_and_hold.generate(1.0, 0.5);

        assert_f32_eq(actual, 0.0);
    }

    #[test]
    fn test_trigger_from_noise_uses_magnitude_for_bipolar_noise() {
        let mut sample_and_hold = SampleAndHold::new();
        sample_and_hold.previous = -0.001;

        assert!(
            sample_and_hold.trigger_from_noise(-0.999),
            "Large negative noise should count as high"
        );
    }

    #[test]
    fn test_unipolar_clock_triggers_and_rearms_across_zero_to_one() {
        let mut sample_and_hold = SampleAndHold::new();
        sample_and_hold.set_clock_source_polarity(UniPolar);

        assert_f32_eq(sample_and_hold.generate(0.3, 0.0), 0.0);
        assert_f32_eq(sample_and_hold.generate(0.3, 1.0), 0.3);
        assert_f32_eq(sample_and_hold.generate(0.8, 0.0), 0.3);
        assert_f32_eq(sample_and_hold.generate(0.8, 1.0), 0.8);
    }

    #[test]
    fn test_unipolar_clock_inside_hysteresis_band_does_not_rearm() {
        let mut sample_and_hold = SampleAndHold::new();
        sample_and_hold.set_clock_source_polarity(UniPolar);
        sample_and_hold.generate(0.3, 1.0);
        sample_and_hold.generate(0.3, 0.5);

        let actual = sample_and_hold.generate(0.8, 1.0);

        let expected = 0.3;
        assert_f32_eq(actual, expected);
    }

    #[test]
    fn test_bipolar_clock_does_not_trigger_below_zero() {
        let mut sample_and_hold = SampleAndHold::new();
        sample_and_hold.set_clock_source_polarity(BiPolar);

        let actual = sample_and_hold.generate(0.3, -0.5);

        assert_f32_eq(actual, 0.0);
    }

    #[test]
    fn test_fixed_polarity_clock_samples_every_call() {
        let mut sample_and_hold = SampleAndHold::new();
        sample_and_hold.set_clock_source_polarity(SourcePolarity::Fixed);

        assert_f32_eq(sample_and_hold.generate(0.2, 0.0), 0.2);
        assert_f32_eq(sample_and_hold.generate(0.9, 0.0), 0.9);
    }

    #[test]
    fn test_new_defaults_to_bipolar_clock() {
        let sample_and_hold = SampleAndHold::new();

        assert_eq!(sample_and_hold.clock_source_polarity, BiPolar);
    }
}
