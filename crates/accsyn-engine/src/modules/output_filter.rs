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