const OUTPUT_HP_FILTER_FREQUENCY: f32 = 22.0;

/// A stereo Highpass filter to remove excess sub frequencies after processing samples
pub struct OutputFilter {
    left_channel: StateVariableHPFilter,
    right_channel: StateVariableHPFilter,
}

impl OutputFilter {
    /// Create a new stereo high pass output filter
    #[must_use]
    pub fn new(sample_rate: u32) -> Self {
        // sample rate is constrained to fixed values with a maximum os 192,000 well within the range of f32
        #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
        let sample_rate_float = sample_rate as f32;

        Self {
            left_channel: StateVariableHPFilter::new(
                OUTPUT_HP_FILTER_FREQUENCY,
                std::f32::consts::FRAC_1_SQRT_2,
                sample_rate_float,
            ),
            right_channel: StateVariableHPFilter::new(
                OUTPUT_HP_FILTER_FREQUENCY,
                std::f32::consts::FRAC_1_SQRT_2,
                sample_rate_float,
            ),
        }
    }

    /// Filter stereo samples
    pub fn process(&mut self, samples: (f32, f32)) -> (f32, f32) {
        (
            self.left_channel.process(samples.0),
            self.right_channel.process(samples.1),
        )
    }
}

/// Trapezoidal State Variable Filter based more or less on Andrew Simper’s (Cytomic) filter
pub struct StateVariableHPFilter {
    feedback1: f32,
    feedback2: f32,
    feedback3: f32,
    damped_resonance: f32,
    bandpass: f32,
    lowpass: f32,
}

impl StateVariableHPFilter {
    /// Instantiate a new filter instance
    #[must_use]
    pub fn new(cutoff_frequency: f32, resonance_factor: f32, sample_rate: f32) -> Self {
        let gain = (std::f32::consts::PI * cutoff_frequency / sample_rate).tan();
        let damped_resonance = 1.0 / resonance_factor;
        let feedback1 = 1.0 / (1.0 + gain * (gain + damped_resonance));
        let feedback2 = gain * feedback1;
        let feedback3 = gain * feedback2;

        Self {
            feedback1,
            feedback2,
            feedback3,
            damped_resonance,
            bandpass: 0.0,
            lowpass: 0.0,
        }
    }

    /// Filter the input sample
    #[inline]
    pub fn process(&mut self, sample: f32) -> f32 {
        let intermediate = sample - self.lowpass;
        let bandpass_output = self.feedback1 * self.bandpass + self.feedback2 * intermediate;
        let lowpass_output =
            self.lowpass + self.feedback2 * self.bandpass + self.feedback3 * intermediate;
        self.bandpass = 2.0 * bandpass_output - self.bandpass;
        self.lowpass = 2.0 * lowpass_output - self.lowpass;
        sample - self.damped_resonance * bandpass_output - lowpass_output
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use accsyn_core::math::f32s_are_equal;
    use std::f32::consts::{FRAC_1_SQRT_2, TAU};

    const SAMPLE_RATE: u32 = 48_000;
    const SETTLE_TOLERANCE: f32 = 1.0e-4;

    /// Run a sine through the filter for `seconds` and return the peak absolute output
    /// observed during the final second (after the filter has settled).
    fn settled_peak(frequency: f32, seconds: u32) -> f32 {
        let mut filter = OutputFilter::new(SAMPLE_RATE);
        let total_samples = SAMPLE_RATE * seconds;
        let settle_samples = total_samples - SAMPLE_RATE;
        let mut peak = 0.0_f32;

        for n in 0..total_samples {
            #[allow(clippy::cast_precision_loss)]
            let phase = TAU * frequency * (n as f32) / (SAMPLE_RATE as f32);
            let sample = phase.sin();
            let (left, _) = filter.process((sample, sample));
            if n >= settle_samples {
                peak = peak.max(left.abs());
            }
        }
        peak
    }

    #[test]
    fn silence_in_produces_silence_out() {
        let mut filter = OutputFilter::new(SAMPLE_RATE);
        let expected_result = (0.0, 0.0);
        for _ in 0..1000 {
            let result = filter.process((0.0, 0.0));
            assert!(
                f32s_are_equal(result.0, expected_result.0)
                    && f32s_are_equal(result.1, expected_result.1),
                "Expected: {expected_result:?}, got: {result:?}"
            );
        }
    }

    #[test]
    fn dc_offset_is_removed() {
        let mut filter = OutputFilter::new(SAMPLE_RATE);
        let mut result = (f32::NAN, f32::NAN);
        for _ in 0..SAMPLE_RATE {
            result = filter.process((1.0, -1.0));
        }
        assert!(
            result.0.abs() < SETTLE_TOLERANCE,
            "Left DC not removed: {result:?}"
        );
        assert!(
            result.1.abs() < SETTLE_TOLERANCE,
            "Right DC not removed: {result:?}"
        );
    }

    #[test]
    fn first_sample_of_step_passes_through_attenuated_but_positive() {
        let mut filter = OutputFilter::new(SAMPLE_RATE);
        let result = filter.process((1.0, 1.0));
        assert!(
            result.0 > 0.0 && result.0 <= 1.0,
            "Expected (0, 1], got: {result:?}"
        );
    }

    #[test]
    fn audible_frequency_passes_with_unity_gain() {
        let peak = settled_peak(1000.0, 2);
        assert!(
            (0.99..=1.01).contains(&peak),
            "Expected peak near 1.0, got: {peak}"
        );
    }

    #[test]
    fn sub_frequency_is_strongly_attenuated() {
        // 2nd order Butterworth at 22 Hz: gain at 5 Hz is ~0.05
        let peak = settled_peak(5.0, 3);
        assert!(peak < 0.1, "Expected peak below 0.1, got: {peak}");
    }

    #[test]
    fn channels_are_processed_independently() {
        let mut filter = OutputFilter::new(SAMPLE_RATE);
        let expected_right = 0.0;
        for n in 0..1000_u16 {
            let left_sample = (f32::from(n) * 0.1).sin();
            let result = filter.process((left_sample, 0.0));
            assert!(
                f32s_are_equal(result.1, expected_right),
                "Expected: {expected_right}, got: {:?}",
                result.1
            );
        }
    }

    #[test]
    fn identical_input_produces_identical_output() {
        let mut filter = OutputFilter::new(SAMPLE_RATE);
        for n in 0..1000_u16 {
            let sample = (f32::from(n) * 0.05).sin();
            let result = filter.process((sample, sample));
            assert!(
                f32s_are_equal(result.0, result.1),
                "Left {} differs from right {}",
                result.0,
                result.1
            );
        }
    }

    #[test]
    fn supported_sample_rates_produce_finite_output() {
        for sample_rate in [44_100, 48_000, 88_200, 96_000, 176_400, 192_000] {
            let mut filter = OutputFilter::new(sample_rate);
            for n in 0..1000_u16 {
                let sample = (f32::from(n) * 0.05).sin();
                let result = filter.process((sample, sample));
                assert!(
                    result.0.is_finite() && result.1.is_finite(),
                    "Non-finite output {result:?} at sample rate {sample_rate}"
                );
            }
        }
    }

    #[test]
    fn state_variable_filter_removes_dc() {
        let mut filter = StateVariableHPFilter::new(100.0, FRAC_1_SQRT_2, 48_000.0);
        let mut result = f32::NAN;
        for _ in 0..48_000 {
            result = filter.process(0.5);
        }
        assert!(
            result.abs() < SETTLE_TOLERANCE,
            "Expected ~0.0, got: {result}"
        );
    }

    #[test]
    fn state_variable_filter_high_frequency_is_nearly_unchanged() {
        let sample_rate = 48_000.0;
        let mut filter = StateVariableHPFilter::new(100.0, FRAC_1_SQRT_2, sample_rate);
        let mut peak = 0.0_f32;
        for n in 0..48_000_u32 {
            #[allow(clippy::cast_precision_loss)]
            let sample = (TAU * 5000.0 * (n as f32) / sample_rate).sin();
            let result = filter.process(sample);
            if n > 4800 {
                peak = peak.max(result.abs());
            }
        }
        assert!(
            (0.98..=1.02).contains(&peak),
            "Expected peak near 1.0, got: {peak}"
        );
    }
}
