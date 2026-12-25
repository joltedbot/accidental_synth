// Derived from https://www.musicdsp.org/en/latest/Filters/253-perfect-lp4-filter.html

use crate::modules::oscillator::constants::DEFAULT_NOTE_FREQUENCY;
use accsyn_core::defaults::Defaults;
use accsyn_core::parameter_types::{FilterPoles, Hertz, NormalizedValue};
use serde::{Deserialize, Serialize};
use std::sync::atomic::AtomicU8;
use std::sync::atomic::Ordering::Relaxed;

/// Number of filter poles in the ladder topology.
pub const NUMBER_OF_FILER_POLES: f32 = 4.0;
const DEFAULT_RESONANCE: f32 = 0.0;
const NATURAL_LOG_OF_4: f32 = 1.386_294_3;
const DENORMAL_GUARD: f32 = 1e-25_f32;
const MIDI_CENTER_NOTE_NUMBER: u8 = 64;
const NOTES_PER_OCTAVE: u8 = 12;
/// Default frequency offset multiplier from key tracking.
pub const DEFAULT_KEY_TRACKING_FREQUENCY_OFFSET: f32 = 1.0;
const MAX_FILTER_PERCENT_OF_NYQUIST: f32 = 0.35;
const POLE_GAIN_COMPENSATION: [f32; 4] = [0.95, 0.965, 0.975, 1.125];

/// Shared atomic parameters for controlling the filter from the UI thread.
#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct FilterParameters {
    /// Filter cutoff frequency in Hz.
    pub cutoff_frequency: Hertz,
    /// Filter resonance amount (0.0-1.0)
    pub resonance: NormalizedValue,
    /// Number of active filter poles (1-4)
    pub filter_poles: FilterPoles,
    /// Key tracking amount controlling cutoff modulation by note pitch
    pub key_tracking_amount: NormalizedValue,
    /// Attenuate the modulation value sent from the currently assigned modulation source
    pub cutoff_modulation_amount: NormalizedValue,
    /// Attenuate the modulation value sent from the currently assigned modulation source
    pub resonance_modulation_amount: NormalizedValue,
    /// Current MIDI note number used for key tracking calculation
    #[serde(skip_serializing)]
    pub current_note_number: AtomicU8,
}

impl FilterParameters {
    /// Replace all the values in this `FilterParameters` with the values from the provided `FilterParameters`.
    pub fn assign_from(&self, parameters: &Self) {
        self.cutoff_frequency.store(
            parameters
                .cutoff_frequency
                .load()
                .clamp(Defaults::MIN_FILTER_CUTOFF, Defaults::MAX_FILTER_CUTOFF),
        );
        self.resonance.store(parameters.resonance.load());
        self.filter_poles.store(parameters.filter_poles.load());
        self.key_tracking_amount
            .store(parameters.key_tracking_amount.load());
        self.cutoff_modulation_amount
            .store(parameters.cutoff_modulation_amount.load());
    }
}

impl Default for FilterParameters {
    fn default() -> Self {
        Self {
            cutoff_frequency: Hertz::new(Defaults::FILTER_FREQUENCY),
            resonance: NormalizedValue::default(),
            filter_poles: FilterPoles::new(Defaults::FILTER_POLES),
            key_tracking_amount: NormalizedValue::new(Defaults::KEY_TRACKING_AMOUNT),
            cutoff_modulation_amount: NormalizedValue::default(),
            resonance_modulation_amount: NormalizedValue::default(),
            current_note_number: AtomicU8::new(0),
        }
    }
}

#[derive(Default, Copy, Clone, Debug, PartialEq)]
struct Coefficients {
    cutoff_coefficient: f32,
    gain_coefficient: f32,
    pole_coefficient: f32,
    resonance_factor: f32,
    adjusted_resonance_factor: f32,
    feedback_gain: f32,
}

#[derive(Default, Copy, Clone, Debug, PartialEq)]
struct LadderState {
    stage1_output: f32,
    stage2_output: f32,
    stage3_output: f32,
    stage4_output: f32,
    input_unit_delay: f32,
    stage1_unit_delay: f32,
    stage2_unit_delay: f32,
    stage3_unit_delay: f32,
}

/// Resonant lowpass ladder filter with configurable pole count and key tracking.
#[derive(Default, Debug)]
pub struct Filter {
    sample_rate: u32,
    max_frequency: f32,
    cutoff_frequency: f32,
    base_cutoff_frequency: f32,
    resonance: f32,
    poles: u8,
    key_tracking_amount: f32,
    key_tracking_frequency_offset: f32,
    current_note_frequency: f32,
    cutoff_modulation_value: f32,
    cutoff_modulation_amount: f32,
    cutoff_envelope_value: f32,
    resonance_modulation_value: f32,
    resonance_modulation_amount: f32,
    coefficients: Coefficients,
    left_ladder_state: LadderState,
    right_ladder_state: LadderState,
}

impl Filter {
    /// Creates a new filter initialized with the maximum cutoff for the given sample rate.
    pub(crate) fn new(sample_rate: u32) -> Self {
        log::debug!(target: "synthesizer::modules::filter", "Constructing Filter Module");

        // Sample rate is always ≤ 192_000, within f32 precision (2²³ = 8_388_608)
        #[allow(clippy::cast_precision_loss)]
        let max_frequency =
            (sample_rate as f32 * MAX_FILTER_PERCENT_OF_NYQUIST).min(Defaults::MAX_FILTER_CUTOFF);

        let cutoff_coefficient = calculate_cutoff_coefficient(max_frequency, sample_rate);
        let gain_coefficient = calculate_gain_coefficient(cutoff_coefficient);
        let pole_coefficient = calculate_pole_coefficient(gain_coefficient);
        let resonance_factor = calculate_resonance_factor(gain_coefficient);
        let adjusted_resonance_factor = calculate_adjusted_resonance_factor(resonance_factor);
        let feedback_gain = calculate_feedback_gain(
            DEFAULT_RESONANCE,
            resonance_factor,
            adjusted_resonance_factor,
        );

        Self {
            sample_rate,
            cutoff_frequency: max_frequency,
            base_cutoff_frequency: max_frequency,
            max_frequency,
            resonance: DEFAULT_RESONANCE,
            poles: Defaults::FILTER_POLES,
            key_tracking_amount: Defaults::KEY_TRACKING_AMOUNT,
            key_tracking_frequency_offset: DEFAULT_KEY_TRACKING_FREQUENCY_OFFSET,
            current_note_frequency: DEFAULT_NOTE_FREQUENCY,
            coefficients: Coefficients {
                cutoff_coefficient,
                gain_coefficient,
                pole_coefficient,
                resonance_factor,
                adjusted_resonance_factor,
                feedback_gain,
            },
            ..Default::default()
        }
    }

    /// Updates all filter settings from the shared parameter block and recalculates coefficients.
    pub fn set_parameters(&mut self, filter_parameters: &FilterParameters) {
        self.store_filter_parameters(filter_parameters);
        self.calculate_coefficients();
    }

    /// Attenuate the modulation source currently assigned to the filter cutoff
    pub fn set_cutoff_modulation_amount(&mut self, modulation_amount: f32) {
        self.cutoff_modulation_amount = modulation_amount;
    }

    /// Processes a stereo sample pair through the ladder filter with envelope and modulation.
    pub fn process(
        &mut self,
        left_sample: f32,
        right_sample: f32,
        envelope_value: f32,
        cutoff_modulation: Option<f32>,
        resonance_modulation: Option<f32>,
    ) -> (f32, f32) {
        self.cutoff_modulation_value =
            cutoff_modulation.unwrap_or_default() * self.cutoff_modulation_amount;
        self.resonance_modulation_value =
            resonance_modulation.unwrap_or_default() * self.resonance_modulation_amount;
        self.cutoff_envelope_value = envelope_value.clamp(-1.0, 1.0);
        self.cutoff_frequency = self.calculate_cutoff_frequency();

        let gain_compensation =
            (POLE_GAIN_COMPENSATION[(self.poles - 1) as usize]) + self.coefficients.feedback_gain;

        let left_output = apply_ladder_filter(
            left_sample,
            &mut self.left_ladder_state,
            &self.coefficients,
            self.poles,
        ) * gain_compensation;

        let right_output = apply_ladder_filter(
            right_sample,
            &mut self.right_ladder_state,
            &self.coefficients,
            self.poles,
        ) * gain_compensation;

        (left_output, right_output)
    }

    fn calculate_cutoff_frequency(&self) -> f32 {
        let key_tracked_cutoff_frequency =
            self.base_cutoff_frequency * self.key_tracking_frequency_offset;

        let envelope_cutoff_frequency = if self.cutoff_envelope_value > 0.0 {
            (self.max_frequency - key_tracked_cutoff_frequency)
                .mul_add(self.cutoff_envelope_value, key_tracked_cutoff_frequency)
        } else if self.cutoff_envelope_value < 0.0 {
            (key_tracked_cutoff_frequency - self.current_note_frequency)
                .mul_add(self.cutoff_envelope_value, key_tracked_cutoff_frequency)
        } else {
            key_tracked_cutoff_frequency
        };

        let modulated_cutoff_frequency =
            envelope_cutoff_frequency + (envelope_cutoff_frequency * self.cutoff_modulation_value);

        if !modulated_cutoff_frequency.is_finite() {
            return self.max_frequency;
        }

        modulated_cutoff_frequency.clamp(Defaults::MIN_FILTER_CUTOFF, self.max_frequency)
    }

    fn calculate_coefficients(&mut self) {
        let cutoff_frequency = self.calculate_cutoff_frequency();
        self.coefficients.cutoff_coefficient =
            calculate_cutoff_coefficient(cutoff_frequency, self.sample_rate);
        self.coefficients.gain_coefficient =
            calculate_gain_coefficient(self.coefficients.cutoff_coefficient);
        self.coefficients.pole_coefficient =
            calculate_pole_coefficient(self.coefficients.gain_coefficient);
        self.coefficients.resonance_factor =
            calculate_resonance_factor(self.coefficients.gain_coefficient);
        self.coefficients.adjusted_resonance_factor =
            calculate_adjusted_resonance_factor(self.coefficients.resonance_factor);
        self.coefficients.feedback_gain = calculate_feedback_gain(
            self.resonance * self.resonance_modulation_value,
            self.coefficients.resonance_factor,
            self.coefficients.adjusted_resonance_factor,
        );
    }

    fn store_filter_parameters(&mut self, parameters: &FilterParameters) {
        self.base_cutoff_frequency = parameters.cutoff_frequency.load();
        self.resonance = parameters.resonance.load();
        self.poles = parameters.filter_poles.load();
        self.key_tracking_amount = parameters.key_tracking_amount.load();
        self.cutoff_modulation_amount = parameters.cutoff_modulation_amount.load();
        self.resonance_modulation_amount = parameters.resonance_modulation_amount.load();
        let current_note_number = parameters.current_note_number.load(Relaxed);
        self.current_note_frequency = Defaults::midi_note_frequency(current_note_number);
        self.key_tracking_frequency_offset = get_tracking_offset_from_midi_note_number(
            current_note_number,
            self.key_tracking_amount,
        );
    }
}

fn apply_ladder_filter(
    sample: f32,
    ladder_state: &mut LadderState,
    coefficients: &Coefficients,
    poles: u8,
) -> f32 {
    let input = coefficients
        .feedback_gain
        .mul_add(-ladder_state.stage4_output, sample);

    ladder_state.stage1_output = calculate_ladder_stage1(input, ladder_state, coefficients);
    ladder_state.stage2_output = calculate_ladder_stage2(ladder_state, coefficients);
    ladder_state.stage3_output = calculate_ladder_stage3(ladder_state, coefficients);
    ladder_state.stage4_output = calculate_ladder_stage4(ladder_state, coefficients);

    ladder_state.stage4_output = calculate_non_linear_saturation(ladder_state.stage4_output);

    ladder_state.input_unit_delay = input;
    ladder_state.stage1_unit_delay = ladder_state.stage1_output + DENORMAL_GUARD;
    ladder_state.stage2_unit_delay = ladder_state.stage2_output + DENORMAL_GUARD;
    ladder_state.stage3_unit_delay = ladder_state.stage3_output + DENORMAL_GUARD;

    match poles {
        1 => ladder_state.stage1_output,
        2 => ladder_state.stage2_output,
        3 => ladder_state.stage3_output,
        _ => ladder_state.stage4_output,
    }
}

fn calculate_ladder_stage4(ladder_state: &LadderState, coefficients: &Coefficients) -> f32 {
    coefficients.pole_coefficient.mul_add(
        -ladder_state.stage4_output,
        ladder_state.stage3_unit_delay.mul_add(
            coefficients.gain_coefficient,
            ladder_state.stage3_output * coefficients.gain_coefficient,
        ),
    )
}

fn calculate_ladder_stage3(ladder_state: &LadderState, coefficients: &Coefficients) -> f32 {
    coefficients.pole_coefficient.mul_add(
        -ladder_state.stage3_output,
        ladder_state.stage2_unit_delay.mul_add(
            coefficients.gain_coefficient,
            ladder_state.stage2_output * coefficients.gain_coefficient,
        ),
    )
}

fn calculate_ladder_stage2(ladder_state: &LadderState, coefficients: &Coefficients) -> f32 {
    coefficients.pole_coefficient.mul_add(
        -ladder_state.stage2_output,
        ladder_state.stage1_unit_delay.mul_add(
            coefficients.gain_coefficient,
            ladder_state.stage1_output * coefficients.gain_coefficient,
        ),
    )
}

fn calculate_ladder_stage1(
    input: f32,
    ladder_state: &LadderState,
    coefficients: &Coefficients,
) -> f32 {
    coefficients.pole_coefficient.mul_add(
        -ladder_state.stage1_output,
        ladder_state.input_unit_delay.mul_add(
            coefficients.gain_coefficient,
            input * coefficients.gain_coefficient,
        ),
    )
}

fn get_tracking_offset_from_midi_note_number(midi_note: u8, key_tracking_amount: f32) -> f32 {
    let delta_from_tracking_reference_note =
        f32::from(midi_note) - f32::from(MIDI_CENTER_NOTE_NUMBER);
    let key_tracking_bipolar = (key_tracking_amount - Defaults::KEY_TRACKING_AMOUNT) * 2.0;
    (key_tracking_bipolar * delta_from_tracking_reference_note / f32::from(NOTES_PER_OCTAVE)).exp2()
}

fn calculate_non_linear_saturation(stage4_output: f32) -> f32 {
    stage4_output - (stage4_output * stage4_output * stage4_output / 6.0)
}

fn calculate_cutoff_coefficient(frequency: f32, sample_rate: u32) -> f32 {
    // Sample rate is always ≤ 192_000, within f32 precision (2²³ = 8_388_608)
    #[allow(clippy::cast_precision_loss)]
    let sample_rate_f32 = sample_rate as f32;
    (frequency + frequency) / sample_rate_f32
}

fn calculate_pole_coefficient(gain_coefficient: f32) -> f32 {
    gain_coefficient + gain_coefficient - 1.0
}

fn calculate_gain_coefficient(cutoff_coefficient: f32) -> f32 {
    cutoff_coefficient * 0.8f32.mul_add(-cutoff_coefficient, 1.8)
}

fn calculate_resonance_factor(gain_coefficient: f32) -> f32 {
    (1.0 - gain_coefficient) * NATURAL_LOG_OF_4
}
fn calculate_adjusted_resonance_factor(resonance_factor: f32) -> f32 {
    resonance_factor.mul_add(resonance_factor, 12.0)
}

fn calculate_feedback_gain(
    resonance: f32,
    resonance_factor: f32,
    adjusted_resonance_factor: f32,
) -> f32 {
    resonance * 6.0f32.mul_add(resonance_factor, adjusted_resonance_factor)
        / 6.0f32.mul_add(-resonance_factor, adjusted_resonance_factor)
}

#[cfg(test)]
mod tests {
    use super::*;
    use accsyn_core::math::f32s_are_equal;

    #[test]
    fn new_returns_filter_with_correct_default_values() {
        let sample_rate = 48000;
        // Sample rate is always ≤ 192_000, within f32 precision (2²³ = 8_388_608)
        #[allow(clippy::cast_precision_loss)]
        let max_frequency = sample_rate as f32 * 0.35;
        let filter = Filter::new(sample_rate);

        assert_eq!(filter.sample_rate, sample_rate);
        assert!(f32s_are_equal(filter.cutoff_frequency, max_frequency));
        assert!(f32s_are_equal(filter.resonance, DEFAULT_RESONANCE));
        assert_eq!(filter.poles, 4);
        assert!(f32s_are_equal(filter.left_ladder_state.stage1_output, 0.0));
        assert!(f32s_are_equal(filter.left_ladder_state.stage2_output, 0.0));
        assert!(f32s_are_equal(filter.left_ladder_state.stage3_output, 0.0));
        assert!(f32s_are_equal(filter.left_ladder_state.stage4_output, 0.0));
        assert!(f32s_are_equal(
            filter.left_ladder_state.input_unit_delay,
            0.0
        ));
        assert!(f32s_are_equal(
            filter.left_ladder_state.stage1_unit_delay,
            0.0
        ));
        assert!(f32s_are_equal(
            filter.left_ladder_state.stage2_unit_delay,
            0.0
        ));
        assert!(f32s_are_equal(
            filter.left_ladder_state.stage3_unit_delay,
            0.0
        ));
        assert!(f32s_are_equal(filter.right_ladder_state.stage1_output, 0.0));
        assert!(f32s_are_equal(filter.right_ladder_state.stage2_output, 0.0));
        assert!(f32s_are_equal(filter.right_ladder_state.stage3_output, 0.0));
        assert!(f32s_are_equal(filter.right_ladder_state.stage4_output, 0.0));
        assert!(f32s_are_equal(
            filter.right_ladder_state.input_unit_delay,
            0.0
        ));
        assert!(f32s_are_equal(
            filter.right_ladder_state.stage1_unit_delay,
            0.0
        ));
        assert!(f32s_are_equal(
            filter.right_ladder_state.stage2_unit_delay,
            0.0
        ));
        assert!(f32s_are_equal(
            filter.right_ladder_state.stage3_unit_delay,
            0.0
        ));

        let expected_cutoff = 0.7;
        let expected_gain = 0.868;
        let expected_pole = 0.735_999_9;
        let expected_res_factor = 0.182_990_88;
        let expected_adj_res_factor = 12.033_485;
        let expected_feedback = 0.0;

        assert!(f32s_are_equal(
            filter.coefficients.cutoff_coefficient,
            expected_cutoff
        ));
        assert!(f32s_are_equal(
            filter.coefficients.gain_coefficient,
            expected_gain
        ));
        assert!(f32s_are_equal(
            filter.coefficients.pole_coefficient,
            expected_pole
        ));
        assert!(f32s_are_equal(
            filter.coefficients.resonance_factor,
            expected_res_factor
        ));
        assert!(f32s_are_equal(
            filter.coefficients.adjusted_resonance_factor,
            expected_adj_res_factor
        ));
        assert!(f32s_are_equal(
            filter.coefficients.feedback_gain,
            expected_feedback
        ));
    }

    #[test]
    fn calculate_cutoff_coefficient_returns_expected_values() {
        let result = calculate_cutoff_coefficient(24000.0, 48000);
        assert!(f32s_are_equal(result, 1.0));

        let result_zero = calculate_cutoff_coefficient(0.0, 48000);
        assert!(f32s_are_equal(result_zero, 0.0));

        let expected_result = 0.833_333_3;
        let result_common = calculate_cutoff_coefficient(20000.0, 48000);
        assert!(f32s_are_equal(result_common, expected_result));
    }

    #[test]
    fn calculate_gain_coefficient_returns_expected_values() {
        let result = calculate_gain_coefficient(1.0);
        assert!(f32s_are_equal(result, 1.0));

        let result_zero = calculate_gain_coefficient(0.0);
        assert!(f32s_are_equal(result_zero, 0.0));

        let cutoff = 0.833_333_3;
        let expected_result = 0.944_444_4;
        let result_common = calculate_gain_coefficient(cutoff);
        assert!(f32s_are_equal(result_common, expected_result));
    }

    #[test]
    fn calculate_pole_coefficient_returns_expected_values() {
        assert!(f32s_are_equal(calculate_pole_coefficient(1.0), 1.0));
        assert!(f32s_are_equal(calculate_pole_coefficient(0.0), -1.0));

        let gain = 0.944_444_4;
        let expected_result = 0.888_888_7;
        assert!(f32s_are_equal(
            calculate_pole_coefficient(gain),
            expected_result
        ));
    }

    #[test]
    fn calculate_resonance_factor_returns_expected_values() {
        assert!(f32s_are_equal(calculate_resonance_factor(1.0), 0.0));

        assert!(f32s_are_equal(
            calculate_resonance_factor(0.0),
            NATURAL_LOG_OF_4
        ));

        let gain = 0.944_444_4;
        let expected_result = 0.077_016_39;
        assert!(f32s_are_equal(
            calculate_resonance_factor(gain),
            expected_result
        ));
    }

    #[test]
    fn calculate_adjusted_resonance_factor_returns_expected_values() {
        assert!(f32s_are_equal(
            calculate_adjusted_resonance_factor(0.0),
            12.0
        ));

        let rf = NATURAL_LOG_OF_4;
        let result = calculate_adjusted_resonance_factor(rf);
        let expected_result = 13.921_812;
        assert!(f32s_are_equal(result, expected_result));
    }

    #[test]
    fn calculate_feedback_gain_returns_expected_values() {
        let resonance = std::f32::consts::PI;
        assert!(f32s_are_equal(
            calculate_feedback_gain(0.0, resonance, resonance),
            0.0
        ));

        let result = calculate_feedback_gain(0.5, 0.0, 12.0);
        assert!(f32s_are_equal(result, 0.5));

        let resonance = 0.7;
        let rf = 0.05;
        let arf = 12.0025;
        let expected_result = 0.735_889_7;
        let result = calculate_feedback_gain(resonance, rf, arf);
        assert!(f32s_are_equal(result, expected_result));
    }

    #[test]
    fn calculate_ladder_stage1_returns_expected_value() {
        let mut filter = Filter::new(48000);
        filter.coefficients.gain_coefficient = 0.5;
        filter.coefficients.pole_coefficient = -0.2;
        let state = LadderState {
            input_unit_delay: 0.3,
            stage1_output: -0.4,
            ..LadderState::default()
        };

        let input = 0.8;
        let expected_result = 0.47;
        let result = calculate_ladder_stage1(input, &state, &filter.coefficients);
        assert!(f32s_are_equal(result, expected_result));
    }

    #[test]
    fn calculate_ladder_stage2_returns_expected_value() {
        let mut filter = Filter::new(48000);
        filter.coefficients.gain_coefficient = 0.6;
        filter.coefficients.pole_coefficient = 0.1;
        let state = LadderState {
            stage1_output: -0.25,
            stage1_unit_delay: 0.15,
            stage2_output: 0.05,
            ..LadderState::default()
        };

        let expected_result = -0.065;
        let result = calculate_ladder_stage2(&state, &filter.coefficients);
        assert!(f32s_are_equal(result, expected_result));
    }

    #[test]
    fn calculate_ladder_stage3_returns_expected_value() {
        let mut filter = Filter::new(48000);
        filter.coefficients.gain_coefficient = 0.7;
        filter.coefficients.pole_coefficient = -0.3;
        let state = LadderState {
            stage2_output: 0.2,
            stage2_unit_delay: -0.1,
            stage3_output: 0.05,
            ..LadderState::default()
        };

        let expected_result = 0.085;
        let result = calculate_ladder_stage3(&state, &filter.coefficients);
        assert!(f32s_are_equal(result, expected_result));
    }

    #[test]
    fn calculate_ladder_stage4_returns_expected_value() {
        let mut filter = Filter::new(48000);
        filter.coefficients.gain_coefficient = 0.4;
        filter.coefficients.pole_coefficient = 0.25;
        let state = LadderState {
            stage3_output: -0.35,
            stage3_unit_delay: 0.22,
            stage4_output: -0.12,
            ..LadderState::default()
        };

        let expected_result = -0.022;
        let result = calculate_ladder_stage4(&state, &filter.coefficients);
        assert!(f32s_are_equal(result, expected_result));
    }

    #[test]
    fn calculate_cutoff_frequency_handles_positive_negative_and_zero_envelope() {
        let mut filter = Filter::new(48000);
        // Isolate the envelope branch: key tracking is 1:1 and modulation is off.
        filter.base_cutoff_frequency = 1000.0;
        filter.key_tracking_frequency_offset = 1.0;
        filter.max_frequency = 5000.0;
        filter.current_note_frequency = 200.0;
        filter.cutoff_modulation_value = 0.0;

        // Zero envelope: cutoff stays at the key-tracked base frequency.
        filter.cutoff_envelope_value = 0.0;
        let expected_zero = 1000.0;
        let result_zero = filter.calculate_cutoff_frequency();
        assert!(
            f32s_are_equal(result_zero, expected_zero),
            "Expected: {expected_zero}, got: {result_zero:?}"
        );

        // Positive envelope: runs from the base frequency up toward max_frequency.
        // 1000 + (5000 - 1000) * 0.5 = 3000.
        filter.cutoff_envelope_value = 0.5;
        let expected_positive = 3000.0;
        let result_positive = filter.calculate_cutoff_frequency();
        assert!(
            f32s_are_equal(result_positive, expected_positive),
            "Expected: {expected_positive}, got: {result_positive:?}"
        );

        // Negative envelope: runs from the base frequency down toward the current note frequency.
        // 1000 + (1000 - 200) * -0.5 = 600.
        filter.cutoff_envelope_value = -0.5;
        let expected_negative = 600.0;
        let result_negative = filter.calculate_cutoff_frequency();
        assert!(
            f32s_are_equal(result_negative, expected_negative),
            "Expected: {expected_negative}, got: {result_negative:?}"
        );
    }

    #[test]
    fn process_combines_key_tracking_envelope_and_modulation_into_the_final_cutoff_frequency() {
        let mut filter = Filter::new(48_000);
        let parameters = FilterParameters::default();
        parameters.cutoff_frequency.store(1000.0);
        parameters.key_tracking_amount.store(0.75); // above center: tracks upward with pitch
        parameters.current_note_number.store(76, Relaxed); // above MIDI_CENTER_NOTE_NUMBER (64)
        let cutoff_modulation_amount = 0.5;
        parameters
            .cutoff_modulation_amount
            .store(cutoff_modulation_amount);
        filter.set_parameters(&parameters);

        // The modulation source value is attenuated by the filter's cutoff modulation amount
        let envelope_amount = 0.5;
        let modulation_source_value = 0.4;
        let modulation_amount = modulation_source_value * cutoff_modulation_amount;
        let _ = filter.process(
            0.0,
            0.0,
            envelope_amount,
            Some(modulation_source_value),
            None,
        );

        let expected_offset = get_tracking_offset_from_midi_note_number(76, 0.75);
        assert!(
            !f32s_are_equal(expected_offset, 1.0),
            "test setup assumption: key tracking should actually shift the base cutoff here"
        );

        let key_tracked_cutoff = 1000.0 * expected_offset;
        let envelope_cutoff = (filter.max_frequency - key_tracked_cutoff)
            .mul_add(envelope_amount, key_tracked_cutoff);
        let expected_cutoff = (envelope_cutoff + (envelope_cutoff * modulation_amount))
            .clamp(Defaults::MIN_FILTER_CUTOFF, filter.max_frequency);

        assert!(
            f32s_are_equal(filter.cutoff_frequency, expected_cutoff),
            "Expected: {expected_cutoff}, got: {:?}",
            filter.cutoff_frequency
        );
    }

    #[test]
    fn calculate_non_linear_saturation_returns_expected_values() {
        let expected_result = 0.0;
        let result = calculate_non_linear_saturation(0.0);
        assert!(f32s_are_equal(result, expected_result));

        let expected_result = 0.7785;
        let result = calculate_non_linear_saturation(0.9);
        assert!(f32s_are_equal(result, expected_result));

        let expected_result = -0.479_166_6;
        let result = calculate_non_linear_saturation(-0.5);
        assert!(f32s_are_equal(result, expected_result));
    }
}
