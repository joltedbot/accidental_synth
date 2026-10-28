use crate::modules::oscillator::constants::DEFAULT_PHASE;
use crate::modules::oscillator::{Oscillator, WaveShape};
use crate::synthesizer::clock::thirty_second_note_duration_from_bpm;
use accsyn_core::casting::f64_to_f32_clamped;
use accsyn_core::defaults::Defaults;
use accsyn_core::math::f32s_are_equal;
use accsyn_core::parameter_types::{Balance, Hertz, LfoRange, NormalizedValue};
use serde::{Deserialize, Serialize};
use std::default::Default;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicU16};
use std::time::Duration;

/// Shared atomic parameters for controlling an LFO from the UI thread.
#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct LfoParameters {
    /// Index id from the `LfoIndex` enum
    pub index: AtomicI32,
    /// LFO oscillation frequency in Hz.
    pub frequency: Hertz,
    /// LFO oscillation frequency in Hz based on clock sync interval and thirty second note duration
    #[serde(skip_serializing)]
    pub synced_frequency: Hertz,
    /// A trigger condition to alert the LFO that a thirty second note event has occured
    #[serde(skip_serializing)]
    pub sync_triggered: AtomicBool,
    /// LFO oscillation frequency in thirty-second notes when synced to a clock
    pub thirty_second_notes: AtomicU16,
    /// Indicates whether the lfo is synced to clock
    pub clock_synced: AtomicBool,
    /// Indicates whether the lfo is synced to key press
    pub key_synced: AtomicBool,
    /// Center value (DC offset) of the LFO output.
    pub center_value: Balance,
    /// Peak-to-peak range of the LFO output.
    pub range: LfoRange,
    /// Starting phase offset of the LFO waveform.
    pub phase: NormalizedValue,
    /// Index selecting the LFO wave shape.
    pub wave_shape: AtomicU8,
    /// Flag to trigger a phase reset on the next processing cycle.
    #[serde(skip_serializing)]
    pub reset: AtomicBool,
    /// Gate state flag: 0 = waiting, 1 = gate triggered
    #[serde(skip_serializing)]
    pub gate_flag: AtomicBool,
}

impl LfoParameters {
    /// Replace all the values in these `LfoParameters` with the values from the provided `LfoParameters`.
    pub fn assign_from(&self, parameters: &Self) {
        self.index.store(parameters.index.load(Relaxed), Relaxed);
        self.frequency.store(parameters.frequency.load());
        self.thirty_second_notes
            .store(parameters.thirty_second_notes.load(Relaxed), Relaxed);
        self.synced_frequency
            .store(parameters.synced_frequency.load());
        self.clock_synced
            .store(parameters.clock_synced.load(Relaxed), Relaxed);
        self.key_synced
            .store(parameters.key_synced.load(Relaxed), Relaxed);
        self.center_value.store(parameters.center_value.load());
        self.range.store(parameters.range.load());
        self.phase.store(parameters.phase.load());
        self.wave_shape
            .store(parameters.wave_shape.load(Relaxed), Relaxed);
        self.reset.store(parameters.reset.load(Relaxed), Relaxed);
    }

    /// Calculated the clock synced lfo frequency represented by the passed duration of a 32nd note and the current
    /// number of thirty-second notes per interval for this lfo
    pub fn set_synced_frequency_from_thirty_second_notes_duration(
        &self,
        thirty_second_note_duration: &Duration,
    ) {
        let thirty_second_notes_per_interval = self.thirty_second_notes.load(Relaxed);
        let new_period =
            f64::from(thirty_second_notes_per_interval) * thirty_second_note_duration.as_secs_f64();
        let new_frequency = 1.0 / new_period;
        self.synced_frequency
            .store(f64_to_f32_clamped(new_frequency));
    }

    /// Calculated the clock synced lfo frequency represented by the passed bpm and the current
    /// number of thirty-second notes per interval for this lfo
    pub fn set_synced_frequency_from_bpm(&self, bpm: u16) {
        let thirty_second_note_duration = thirty_second_note_duration_from_bpm(bpm);
        let thirty_second_notes_per_interval = self.thirty_second_notes.load(Relaxed);
        let new_period =
            f64::from(thirty_second_notes_per_interval) * thirty_second_note_duration.as_secs_f64();
        let new_frequency = 1.0 / new_period;
        self.synced_frequency
            .store(f64_to_f32_clamped(new_frequency));
    }
}

impl Default for LfoParameters {
    fn default() -> Self {
        Self {
            index: AtomicI32::new(0),
            frequency: Hertz::new(Defaults::LFO_FREQUENCY),
            synced_frequency: Hertz::new(Defaults::LFO_SYNCED_FREQUENCY),
            sync_triggered: AtomicBool::new(false),
            thirty_second_notes: AtomicU16::new(Defaults::LFO_THIRTY_SECOND_NOTES),
            clock_synced: AtomicBool::new(Defaults::CLOCK_SYNCED_STATE),
            key_synced: AtomicBool::new(Defaults::KEY_SYNCED_STATE),
            center_value: Balance::new(Defaults::LFO_CENTER_VALUE),
            range: LfoRange::new(Defaults::LFO_MAX_RANGE),
            phase: NormalizedValue::new(Defaults::LFO_PHASE),
            wave_shape: AtomicU8::new(WaveShape::default() as u8),
            reset: AtomicBool::new(Defaults::LFO_RESET_STATE),
            gate_flag: AtomicBool::new(Defaults::LFO_GATE_STATE),
        }
    }
}

/// Low-frequency oscillator for modulating synthesis parameters.
pub struct Lfo {
    oscillator: Oscillator,
    frequency: f32,
    sync_armed: bool,
    clock_synced: bool,
    key_synced: bool,
    center_value: f32,
    wave_shape_index: u8,
    range: f32,
    phase: f32,
}

impl Lfo {
    /// Creates a new LFO with default frequency, range, and sine wave shape.
    #[must_use]
    pub fn new(sample_rate: u32) -> Self {
        log::debug!(target: "synthesizer::modules::lfo", "Constructing LFO Module");
        let oscillator = Oscillator::new(sample_rate, WaveShape::Sine);
        Self {
            oscillator,
            frequency: Defaults::LFO_FREQUENCY,
            sync_armed: false,
            clock_synced: false,
            key_synced: false,
            center_value: Defaults::LFO_CENTER_VALUE,
            range: Defaults::LFO_MAX_RANGE,
            phase: Defaults::LFO_PHASE,
            wave_shape_index: WaveShape::Sine as u8,
        }
    }

    /// Updates all LFO settings from the shared parameter block.
    pub fn set_parameters(&mut self, parameters: &LfoParameters) {
        self.set_clock_synced(parameters);
        self.set_key_synced(parameters.key_synced.load(Relaxed));
        if parameters.gate_flag.swap(false, Relaxed) {
            self.handle_gate_flag();
        }
        self.set_center_value(parameters.center_value.load());
        self.set_range(parameters.range.load());
        self.set_phase(parameters.phase.load());
        self.set_wave_shape(parameters.wave_shape.load(Relaxed));
        if self.sync_armed && parameters.sync_triggered.load(Relaxed) {
            self.reset();
            parameters.reset.store(false, Relaxed);
            self.sync_armed = false;
        }
        if parameters.reset.load(Relaxed) {
            self.reset();
            parameters.reset.store(false, Relaxed);
        }
    }

    fn set_clock_synced(&mut self, parameters: &LfoParameters) {
        if parameters.clock_synced.load(Relaxed) {
            if !self.clock_synced {
                self.sync_armed = true;
                self.clock_synced = true;
            }
            self.set_frequency(parameters.synced_frequency.load());
        } else {
            self.clock_synced = false;
            self.sync_armed = false;
            self.set_frequency(parameters.frequency.load());
        }
    }

    fn handle_gate_flag(&mut self) {
        if !self.key_synced {
            return;
        }

        if self.clock_synced {
            self.sync_armed = true;
            return;
        }

        self.reset();
    }

    /// Generates the next LFO output sample, scaled by center value and range.
    pub fn generate(&mut self, modulation: Option<f32>) -> f32 {
        if self.range == 0.0 || self.frequency == 0.0 {
            return 0.0;
        }
        let wave_sample = self.oscillator.generate(modulation, None, None);
        wave_sample.mul_add(self.range / 2.0, self.center_value)
    }

    /// Sets the LFO frequency in Hz, clamped to the valid range.
    pub fn set_frequency(&mut self, frequency: f32) {
        self.frequency = frequency.clamp(Defaults::MIN_LFO_FREQUENCY, Defaults::MAX_LFO_FREQUENCY);
        self.oscillator.set_frequency(self.frequency);
    }

    /// Sets the key synced state
    pub fn set_key_synced(&mut self, is_synced: bool) {
        self.key_synced = is_synced;
    }

    /// Sets the LFO center value (DC offset), clamped to [-1, 1].
    pub fn set_center_value(&mut self, center_value: f32) {
        self.center_value = center_value.clamp(
            Defaults::MIN_LFO_CENTER_VALUE,
            Defaults::MAX_LFO_CENTER_VALUE,
        );
    }

    /// Sets the LFO output range (peak-to-peak), clamped to valid bounds or zero.
    pub fn set_range(&mut self, range: f32) {
        self.range = if range == 0.0 {
            0.0
        } else {
            range.clamp(Defaults::MIN_LFO_RANGE, Defaults::MAX_LFO_RANGE)
        }
    }

    /// Sets the LFO wave shape by numeric index, updating the oscillator if changed.
    pub fn set_wave_shape(&mut self, wave_shape_index: u8) {
        if wave_shape_index != self.wave_shape_index {
            let wave_shape = WaveShape::from_index(wave_shape_index);
            self.oscillator.set_wave_shape(wave_shape);
            self.wave_shape_index = wave_shape_index;
        }
    }

    /// Sets the LFO phase offset, updating the oscillator if the value changed.
    pub fn set_phase(&mut self, phase: f32) {
        if !f32s_are_equal(self.phase, phase) {
            self.oscillator.set_phase(phase);
            self.phase = phase;
        }
    }

    // The default phase is a hand set value of 0.0 so it will never exceed f32::MAX
    #[allow(clippy::cast_possible_truncation)]
    fn reset(&mut self) {
        self.phase = DEFAULT_PHASE as f32;
        self.oscillator.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_RATE: u32 = 48000;

    // Tests for generate() - early return branching
    #[test]
    fn test_generate_returns_zero_when_range_is_zero() {
        let mut lfo = Lfo::new(SAMPLE_RATE);
        lfo.set_frequency(1.0);
        lfo.set_range(0.0);
        lfo.set_center_value(0.5);

        let actual = lfo.generate(None);
        let expected = 0.0;

        assert!(f32s_are_equal(actual, expected));
    }

    // Tests for set_frequency() - clamping logic
    #[test]
    fn test_set_frequency_clamps_to_minimum() {
        let mut lfo = Lfo::new(SAMPLE_RATE);
        let below_min = Defaults::MIN_LFO_FREQUENCY - 1.0;

        lfo.set_frequency(below_min);
        let actual = lfo.frequency;
        let expected = Defaults::MIN_LFO_FREQUENCY;

        assert!(f32s_are_equal(actual, expected));
    }

    #[test]
    fn test_set_frequency_clamps_to_maximum() {
        let mut lfo = Lfo::new(SAMPLE_RATE);
        let above_max = Defaults::MAX_LFO_FREQUENCY + 1.0;

        lfo.set_frequency(above_max);
        let actual = lfo.frequency;
        let expected = Defaults::MAX_LFO_FREQUENCY;

        assert!(f32s_are_equal(actual, expected));
    }

    // Tests for set_center_value() - clamping logic
    #[test]
    fn test_set_center_value_clamps_to_minimum() {
        let mut lfo = Lfo::new(SAMPLE_RATE);
        let below_min = Defaults::MIN_LFO_CENTER_VALUE - 1.0;

        lfo.set_center_value(below_min);
        let actual = lfo.center_value;
        let expected = Defaults::MIN_LFO_CENTER_VALUE;

        assert!(f32s_are_equal(actual, expected));
    }

    #[test]
    fn test_set_center_value_clamps_to_maximum() {
        let mut lfo = Lfo::new(SAMPLE_RATE);
        let above_max = Defaults::MAX_LFO_CENTER_VALUE + 1.0;

        lfo.set_center_value(above_max);
        let actual = lfo.center_value;
        let expected = Defaults::MAX_LFO_CENTER_VALUE;

        assert!(f32s_are_equal(actual, expected));
    }

    // Tests for set_range() - special zero handling and clamping
    #[test]
    fn test_set_range_zero_returns_zero() {
        let mut lfo = Lfo::new(SAMPLE_RATE);

        lfo.set_range(0.0);
        let actual = lfo.range;
        let expected = 0.0;

        assert!(f32s_are_equal(actual, expected));
    }

    #[test]
    fn test_set_range_clamps_to_minimum() {
        let mut lfo = Lfo::new(SAMPLE_RATE);
        let below_min = Defaults::MIN_LFO_RANGE - 0.1;

        lfo.set_range(below_min);
        let actual = lfo.range;
        let expected = Defaults::MIN_LFO_RANGE;

        assert!(f32s_are_equal(actual, expected));
    }

    #[test]
    fn test_set_range_clamps_to_maximum() {
        let mut lfo = Lfo::new(SAMPLE_RATE);
        let above_max = Defaults::MAX_LFO_RANGE + 1.0;

        lfo.set_range(above_max);
        let actual = lfo.range;
        let expected = Defaults::MAX_LFO_RANGE;

        assert!(f32s_are_equal(actual, expected));
    }

    // Tests for set_wave_shape() - conditional update logic
    #[test]
    fn test_set_wave_shape_updates_when_changed() {
        let mut lfo = Lfo::new(SAMPLE_RATE);
        let initial_wave_shape = WaveShape::Sine as u8;
        let new_wave_shape = WaveShape::Square as u8;

        assert_eq!(lfo.wave_shape_index, initial_wave_shape);

        lfo.set_wave_shape(new_wave_shape);
        let actual = lfo.wave_shape_index;
        let expected = new_wave_shape;

        assert_eq!(actual, expected);
    }

    #[test]
    fn test_set_wave_shape_does_not_update_when_same() {
        let mut lfo = Lfo::new(SAMPLE_RATE);
        let wave_shape = WaveShape::Sine as u8;

        lfo.set_wave_shape(wave_shape);
        let actual = lfo.wave_shape_index;
        let expected = wave_shape;

        assert_eq!(actual, expected);
    }

    // Tests for set_phase() - conditional update logic
    #[test]
    fn test_set_phase_updates_when_changed() {
        let mut lfo = Lfo::new(SAMPLE_RATE);
        let initial_phase = Defaults::LFO_PHASE;
        let new_phase = 1.5;

        assert!(f32s_are_equal(lfo.phase, initial_phase));

        lfo.set_phase(new_phase);
        let actual = lfo.phase;
        let expected = new_phase;

        assert!(f32s_are_equal(actual, expected));
    }

    #[test]
    fn test_set_phase_does_not_update_when_same() {
        let mut lfo = Lfo::new(SAMPLE_RATE);
        let phase = 1.0;

        lfo.set_phase(phase);
        lfo.set_phase(phase); // Set again with same value

        let actual = lfo.phase;
        let expected = phase;

        assert!(f32s_are_equal(actual, expected));
    }

    // --- Synchronization state-machine transition tests ---
    //
    // These drive `set_parameters` through multi-call sequences and assert on `generate()`
    // output traces (or, where noted, on the private `sync_armed` flag alongside a trace) rather
    // than only private booleans, so a test failure reflects an actual audible behavior change.
    // Where a test needs to know "did a phase reset really happen," it compares against calling
    // the private `reset()` method directly (available since this module is the same file), not
    // against a fresh `Lfo::new` instance — that avoids depending on `Oscillator::new` and
    // `Oscillator::reset` happening to produce equivalent phase state, which is a fact about a
    // different module and not part of what these tests are meant to pin.

    /// 1000 Hz at 48 kHz is one cycle every 48 samples — fast enough that a handful of
    /// `generate()` calls clearly moves the phase away from its start position.
    fn synced_lfo_parameters() -> LfoParameters {
        let parameters = LfoParameters::default();
        parameters.frequency.store(1000.0);
        parameters.synced_frequency.store(1000.0);
        parameters.range.store(1.0);
        parameters
    }

    fn key_and_clock_synced_parameters() -> LfoParameters {
        let parameters = synced_lfo_parameters();
        parameters.key_synced.store(true, Relaxed);
        parameters.clock_synced.store(true, Relaxed);
        parameters
    }

    /// Builds an `Lfo` with key sync and clock sync both enabled, with the initial auto-arm that
    /// enabling clock sync causes (see `set_clock_synced`) already fired and consumed via one
    /// clock boundary — so a test can exercise gate-triggered arming in isolation from that
    /// initial arm.
    fn settled_key_and_clock_synced_lfo() -> (Lfo, LfoParameters) {
        let parameters = key_and_clock_synced_parameters();
        let mut lfo = Lfo::new(SAMPLE_RATE);
        lfo.set_parameters(&parameters); // auto-arms because clock sync just turned on
        parameters.sync_triggered.store(true, Relaxed);
        lfo.set_parameters(&parameters); // settles (fires and consumes) the initial auto-arm
        parameters.sync_triggered.store(false, Relaxed);
        (lfo, parameters)
    }

    fn trace(lfo: &mut Lfo, samples: usize) -> Vec<f32> {
        (0..samples).map(|_| lfo.generate(None)).collect()
    }

    fn traces_are_equal(a: &[f32], b: &[f32]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(x, y)| f32s_are_equal(*x, *y))
    }

    #[test]
    fn key_sync_with_clock_sync_disabled_resets_phase_immediately_on_gate() {
        let parameters = synced_lfo_parameters();
        parameters.key_synced.store(true, Relaxed);

        let mut lfo = Lfo::new(SAMPLE_RATE);
        lfo.set_parameters(&parameters);
        let _ = trace(&mut lfo, 25); // advance away from the start phase

        let mut ground_truth = Lfo::new(SAMPLE_RATE);
        ground_truth.set_parameters(&parameters);
        let _ = trace(&mut ground_truth, 25);
        ground_truth.reset(); // direct reset from the same advanced point, as ground truth

        parameters.gate_flag.store(true, Relaxed);
        lfo.set_parameters(&parameters); // should reset immediately via the gate path

        let actual = trace(&mut lfo, 5);
        let expected = trace(&mut ground_truth, 5);
        assert!(
            traces_are_equal(&actual, &expected),
            "key sync with clock sync disabled should reset phase immediately on gate: \
             got {actual:?}, expected {expected:?}"
        );
    }

    #[test]
    fn key_sync_while_clock_synced_arms_but_waits_for_the_next_clock_boundary() {
        let (mut armed, parameters) = settled_key_and_clock_synced_lfo();
        let (mut not_armed, _) = settled_key_and_clock_synced_lfo();
        let _ = trace(&mut armed, 25);
        let _ = trace(&mut not_armed, 25);

        parameters.gate_flag.store(true, Relaxed);
        armed.set_parameters(&parameters); // arms but must not reset yet

        let armed_trace = trace(&mut armed, 5);
        let not_armed_trace = trace(&mut not_armed, 5);
        assert!(
            traces_are_equal(&armed_trace, &not_armed_trace),
            "an armed-but-not-yet-triggered gate must not reset phase: got {armed_trace:?}, \
             expected {not_armed_trace:?}"
        );
    }

    #[test]
    fn armed_key_sync_resets_phase_once_the_clock_boundary_fires() {
        let (mut lfo, parameters) = settled_key_and_clock_synced_lfo();
        let (mut ground_truth, _) = settled_key_and_clock_synced_lfo();
        let _ = trace(&mut lfo, 25);
        let _ = trace(&mut ground_truth, 25);

        parameters.gate_flag.store(true, Relaxed);
        lfo.set_parameters(&parameters); // arm via the gate
        assert!(
            !parameters.gate_flag.load(Relaxed),
            "the gate flag must be cleared (consumed) after being read"
        );
        ground_truth.reset(); // direct reset, bypassing the state machine, as ground truth

        parameters.sync_triggered.store(true, Relaxed);
        lfo.set_parameters(&parameters); // should fire the armed reset
        assert!(!lfo.sync_armed, "sync_armed must be consumed after firing");

        let actual = trace(&mut lfo, 5);
        let expected = trace(&mut ground_truth, 5);
        assert!(
            traces_are_equal(&actual, &expected),
            "an armed key-sync gate must reset phase once the clock boundary fires: \
             got {actual:?}, expected {expected:?}"
        );
    }

    #[test]
    fn armed_key_sync_does_not_refire_on_a_repeated_clock_trigger() {
        fn advance_through_one_armed_reset(parameters: &LfoParameters) -> Lfo {
            let mut lfo = Lfo::new(SAMPLE_RATE);
            lfo.set_parameters(parameters); // auto-arms because clock sync just turned on
            parameters.sync_triggered.store(true, Relaxed);
            lfo.set_parameters(parameters); // settles the initial auto-arm
            parameters.sync_triggered.store(false, Relaxed);
            let _ = trace(&mut lfo, 25);

            parameters.gate_flag.store(true, Relaxed);
            lfo.set_parameters(parameters); // arm via the gate
            parameters.sync_triggered.store(true, Relaxed);
            lfo.set_parameters(parameters); // first clock boundary: fires the armed reset
            parameters.sync_triggered.store(false, Relaxed);
            let _ = trace(&mut lfo, 5);
            lfo
        }

        let parameters = key_and_clock_synced_parameters();
        let mut lfo = advance_through_one_armed_reset(&parameters);
        let mut control = advance_through_one_armed_reset(&parameters);

        // A repeated clock trigger, with no new gate event since the first firing, must not
        // reset phase again.
        parameters.sync_triggered.store(true, Relaxed);
        lfo.set_parameters(&parameters);

        let actual = trace(&mut lfo, 5);
        let expected = trace(&mut control, 5);
        assert!(
            traces_are_equal(&actual, &expected),
            "a repeated clock trigger with no new arming gate event must not reset phase again: \
             got {actual:?}, expected {expected:?}"
        );
    }

    #[test]
    fn disabling_clock_sync_disarms_a_pending_reset() {
        let parameters = key_and_clock_synced_parameters();
        let mut lfo = Lfo::new(SAMPLE_RATE);
        lfo.set_parameters(&parameters); // enabling clock sync auto-arms
        assert!(
            lfo.sync_armed,
            "enabling clock sync should arm the LFO for the next clock boundary"
        );

        parameters.clock_synced.store(false, Relaxed);
        lfo.set_parameters(&parameters); // disabling clock sync should disarm
        assert!(
            !lfo.sync_armed,
            "disabling clock sync should disarm a pending reset"
        );

        let _ = trace(&mut lfo, 25);

        let mut control = Lfo::new(SAMPLE_RATE);
        control.set_parameters(&synced_lfo_parameters()); // never touches clock sync at all
        let _ = trace(&mut control, 25);

        // A late-arriving trigger pulse must have no effect, since the arm was cleared.
        parameters.sync_triggered.store(true, Relaxed);
        lfo.set_parameters(&parameters);

        let actual = trace(&mut lfo, 5);
        let expected = trace(&mut control, 5);
        assert!(
            traces_are_equal(&actual, &expected),
            "a sync_triggered pulse after clock sync was disabled (disarming the pending \
             reset) must not reset phase: got {actual:?}, expected {expected:?}"
        );
    }

    #[test]
    fn a_consumed_reset_flag_does_not_fire_again_on_a_later_call() {
        let parameters = synced_lfo_parameters();
        parameters.reset.store(true, Relaxed);

        let mut lfo = Lfo::new(SAMPLE_RATE);
        lfo.set_parameters(&parameters); // fires the manual reset, consumes the flag
        assert!(
            !parameters.reset.load(Relaxed),
            "the reset flag must be cleared (consumed) after firing"
        );

        // From here `parameters.reset` stays false. Two instances built from these same
        // (already-consumed) parameters, one given an extra `set_parameters` call mid-sequence:
        // if the flag were still live, that extra call would reset phase and the traces below
        // would diverge.
        let mut with_extra_call = Lfo::new(SAMPLE_RATE);
        with_extra_call.set_parameters(&parameters);
        let _ = trace(&mut with_extra_call, 25);
        with_extra_call.set_parameters(&parameters);

        let mut without_extra_call = Lfo::new(SAMPLE_RATE);
        without_extra_call.set_parameters(&parameters);
        let _ = trace(&mut without_extra_call, 25);

        let with_extra = trace(&mut with_extra_call, 5);
        let without_extra = trace(&mut without_extra_call, 5);
        assert!(
            traces_are_equal(&with_extra, &without_extra),
            "an extra set_parameters call with an already-consumed reset flag must not perturb \
             phase: got {with_extra:?}, expected {without_extra:?}"
        );
    }

    #[test]
    fn switching_between_free_running_and_synced_frequency_updates_the_active_frequency() {
        let parameters = synced_lfo_parameters(); // frequency 1000.0, synced_frequency 1000.0
        parameters.synced_frequency.store(7.0);

        let mut lfo = Lfo::new(SAMPLE_RATE);

        parameters.clock_synced.store(false, Relaxed);
        lfo.set_parameters(&parameters);
        assert!(
            f32s_are_equal(lfo.frequency, 1000.0),
            "free-running should use `frequency`, got {}",
            lfo.frequency
        );

        parameters.clock_synced.store(true, Relaxed);
        lfo.set_parameters(&parameters);
        assert!(
            f32s_are_equal(lfo.frequency, 7.0),
            "clock-synced should use `synced_frequency`, got {}",
            lfo.frequency
        );

        parameters.clock_synced.store(false, Relaxed);
        lfo.set_parameters(&parameters);
        assert!(
            f32s_are_equal(lfo.frequency, 1000.0),
            "switching back to free-running should restore `frequency`, got {}",
            lfo.frequency
        );
    }

    // Tests for the clock synced frequency setters
    #[test]
    fn synced_frequency_from_bpm_is_the_inverse_of_the_interval_period() {
        // (bpm, 32nd notes per interval, expected Hz)
        let cases = [
            (120, 8, 2.0),  // a quarter note at 120 bpm is 0.5s
            (60, 8, 1.0),   // a quarter note at 60 bpm is 1s
            (120, 32, 0.5), // one bar at 120 bpm is 2s
            (120, 1, 16.0), // a 32nd note at 120 bpm is 62.5ms
        ];

        for (bpm, thirty_second_notes, expected) in cases {
            let parameters = LfoParameters::default();
            parameters
                .thirty_second_notes
                .store(thirty_second_notes, Relaxed);

            parameters.set_synced_frequency_from_bpm(bpm);

            let actual = parameters.synced_frequency.load();
            assert!(
                f32s_are_equal(actual, expected),
                "bpm {bpm}, {thirty_second_notes} notes: Expected: {expected}, got: {actual:?}"
            );
        }
    }

    #[test]
    fn synced_frequency_from_bpm_clamps_bpm_to_the_supported_range() {
        let parameters = LfoParameters::default();
        parameters.thirty_second_notes.store(8, Relaxed);

        parameters.set_synced_frequency_from_bpm(0);
        let slowest = parameters.synced_frequency.load();
        parameters.set_synced_frequency_from_bpm(Defaults::MIN_BEATS_PER_MINUTE);
        let expected = parameters.synced_frequency.load();
        assert!(
            f32s_are_equal(slowest, expected),
            "bpm 0 should behave as the minimum bpm. Expected: {expected}, got: {slowest:?}"
        );

        parameters.set_synced_frequency_from_bpm(u16::MAX);
        let fastest = parameters.synced_frequency.load();
        parameters.set_synced_frequency_from_bpm(Defaults::MAX_BEATS_PER_MINUTE);
        let expected = parameters.synced_frequency.load();
        assert!(
            f32s_are_equal(fastest, expected),
            "bpm u16::MAX should behave as the maximum bpm. Expected: {expected}, got: {fastest:?}"
        );
    }

    #[test]
    fn synced_frequency_with_zero_notes_per_interval_is_bounded_not_infinite() {
        // The default interval is 0 notes, a divide by zero in the period calculation
        let parameters = LfoParameters::default();
        parameters.thirty_second_notes.store(0, Relaxed);

        parameters.set_synced_frequency_from_bpm(120);

        let actual = parameters.synced_frequency.load();
        let expected = Defaults::MAX_HERTZ_VALUE;
        assert!(
            f32s_are_equal(actual, expected),
            "Expected: {expected}, got: {actual:?}"
        );
    }

    #[test]
    fn synced_frequency_from_note_duration_matches_from_bpm() {
        let parameters = LfoParameters::default();
        parameters.thirty_second_notes.store(8, Relaxed);
        let thirty_second_note_duration = Duration::from_micros(62_500); // 120 bpm

        parameters
            .set_synced_frequency_from_thirty_second_notes_duration(&thirty_second_note_duration);
        let from_duration = parameters.synced_frequency.load();

        parameters.set_synced_frequency_from_bpm(120);
        let from_bpm = parameters.synced_frequency.load();

        let expected = 2.0;
        assert!(
            f32s_are_equal(from_duration, expected),
            "Expected: {expected}, got: {from_duration:?}"
        );
        assert!(
            f32s_are_equal(from_duration, from_bpm),
            "Expected: {from_bpm}, got: {from_duration:?}"
        );
    }
}
