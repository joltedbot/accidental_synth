use accsyn_core::parameter_types::{Milliseconds, NormalizedValue};
use serde::{Deserialize, Serialize};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8};

const ENVELOPE_MAX_LEVEL: f32 = 1.0;
const ENVELOPE_MIN_LEVEL: f32 = 0.0;
const MIN_SUSTAIN_LEVEL: f32 = 0.0;
const MAX_SUSTAIN_LEVEL: f32 = 1.0;
const DEFAULT_EG_AMOUNT: f32 = 1.0;
/// Default per-sample level increment during the attack stage.
pub const DEFAULT_ATTACK_LEVEL_INCREMENT: f32 = 0.0001;
/// Default per-sample level increment during the decay stage.
pub const DEFAULT_DECAY_LEVEL_INCREMENT: f32 = 0.0001;
/// Default decay time in milliseconds.
pub const DEFAULT_DECAY_MILLISECONDS: f32 = 200.0;
/// Default per-sample level increment during the release stage.
pub const DEFAULT_RELEASE_LEVEL_INCREMENT: f32 = 0.0001;
/// Default envelope modulation amount (1.0 = full).
pub const DEFAULT_ENVELOPE_AMOUNT: f32 = 1.0;
/// Sustain pedal default state
pub const DEFAULT_SUSTAIN_PEDAL: bool = false;
/// Envelope inversion default state
pub const DEFAULT_IS_INVERTED: bool = false;
/// Envelope legato mode default state
pub const DEFAULT_LEGATO_IS_ENABLED: bool = false;
/// Default sustain level as a normalized value.
pub const DEFAULT_ENVELOPE_SUSTAIN_LEVEL: f32 = 0.8;
/// Default time in milliseconds for attack, decay, and release stages.
pub const DEFAULT_ENVELOPE_MILLISECONDS: u32 = 200;
/// Minimum attack time in milliseconds.
pub const MIN_ATTACK_MILLISECONDS: u32 = 1;
/// Maximum attack time in milliseconds.
pub const MAX_ATTACK_MILLISECONDS: u32 = 5000;
/// Minimum decay time in milliseconds.
pub const MIN_DECAY_MILLISECONDS: u32 = 10;
/// Maximum decay time in milliseconds.
pub const MAX_DECAY_MILLISECONDS: u32 = 5000;
/// Minimum release time in milliseconds.
pub const MIN_RELEASE_MILLISECONDS: u32 = 10;
/// Maximum release time in milliseconds.
pub const MAX_RELEASE_MILLISECONDS: u32 = 10000;

/// Shared atomic parameters for controlling an ADSR envelope from the UI thread.
#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct EnvelopeParameters {
    /// Index id from the `EnvelopeIndex` enum
    pub index: AtomicI32,
    /// Attack time in milliseconds.
    pub attack_ms: Milliseconds,
    /// Decay time in milliseconds.
    pub decay_ms: Milliseconds,
    /// Release time in milliseconds.
    pub release_ms: Milliseconds,
    /// Sustain level as a normalized 0.0-1.0 value.
    pub sustain_level: NormalizedValue,
    /// Envelope modulation depth amount.
    pub amount: NormalizedValue,
    /// Whether the MIDI sustain pedal is held.
    pub sustain_pedal: AtomicBool,
    /// Whether the envelope output is inverted.
    pub is_inverted: AtomicBool,
    /// Whether notes are played legato or trigger every time
    pub legato_is_enabled: AtomicBool,
    /// Gate state flag: 0 = waiting, 1 = gate on, 2 = gate off, 3 = gate reset
    #[serde(skip_serializing)]
    pub gate_flag: AtomicU8,
}

impl EnvelopeParameters {
    /// Replace all the values in this `EnvelopeParameters` with the values from the provided `EnvelopeParameters`.
    pub fn assign_from(&self, parameters: &Self) {
        self.index.store(parameters.index.load(Relaxed), Relaxed);
        self.attack_ms.store(
            parameters
                .attack_ms
                .load()
                .clamp(MIN_ATTACK_MILLISECONDS, MAX_ATTACK_MILLISECONDS),
        );
        self.decay_ms.store(
            parameters
                .decay_ms
                .load()
                .clamp(MIN_DECAY_MILLISECONDS, MAX_DECAY_MILLISECONDS),
        );
        self.release_ms.store(
            parameters
                .release_ms
                .load()
                .clamp(MIN_RELEASE_MILLISECONDS, MAX_RELEASE_MILLISECONDS),
        );
        self.sustain_level.store(parameters.sustain_level.load());
        self.amount.store(parameters.amount.load());
        self.sustain_pedal
            .store(parameters.sustain_pedal.load(Relaxed), Relaxed);
        self.is_inverted
            .store(parameters.is_inverted.load(Relaxed), Relaxed);
        self.gate_flag
            .store(parameters.gate_flag.load(Relaxed), Relaxed);
    }
}

impl Default for EnvelopeParameters {
    fn default() -> Self {
        Self {
            index: AtomicI32::new(0),
            attack_ms: Milliseconds::new(DEFAULT_ENVELOPE_MILLISECONDS),
            decay_ms: Milliseconds::new(DEFAULT_ENVELOPE_MILLISECONDS),
            sustain_level: NormalizedValue::new(DEFAULT_ENVELOPE_SUSTAIN_LEVEL),
            release_ms: Milliseconds::new(DEFAULT_ENVELOPE_MILLISECONDS),
            amount: NormalizedValue::new(DEFAULT_ENVELOPE_AMOUNT),
            is_inverted: AtomicBool::new(DEFAULT_IS_INVERTED),
            legato_is_enabled: AtomicBool::new(DEFAULT_LEGATO_IS_ENABLED),
            gate_flag: AtomicU8::new(0),
            sustain_pedal: AtomicBool::new(DEFAULT_SUSTAIN_PEDAL),
        }
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub(crate) enum Stage {
    #[default]
    Off,
    Attack,
    Decay,
    Sustain,
    Release,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum StageAction {
    Start,
    Stop,
    NextStage,
}

/// ADSR envelope generator that produces a control signal over time.
#[derive(Default, Debug, Clone, Copy, PartialEq)]
#[allow(clippy::struct_excessive_bools)]
pub struct Envelope {
    stage: Stage,
    level: f32,
    sample_rate: u32,
    amount: f32,
    is_inverted: bool,
    milliseconds_per_sample: f32,
    attack_level_increment: f32,
    decay_milliseconds: f32,
    decay_level_increment: f32,
    sustain_level: f32,
    sustain_pedal: bool,
    gate_hold: bool,
    release_level_increment: f32,
    legato_is_enabled: bool,
}

impl Envelope {
    /// Creates a new envelope generator initialized to the Off stage.
    #[must_use]
    pub fn new(sample_rate: u32) -> Self {
        log::debug!(target: "synthesizer::modules::envelope", "Constructing Envelope Module");

        // Sample rate is always ≤ 192_000, within f32 precision (2²³ = 8_388_608)
        #[allow(clippy::cast_precision_loss)]
        let sample_rate_f32 = sample_rate as f32;
        let milliseconds_per_sample = 1000.0 / sample_rate_f32;

        Self {
            level: ENVELOPE_MIN_LEVEL,
            sample_rate,
            milliseconds_per_sample,
            is_inverted: false,
            amount: DEFAULT_EG_AMOUNT,
            sustain_level: DEFAULT_ENVELOPE_SUSTAIN_LEVEL,
            attack_level_increment: DEFAULT_ATTACK_LEVEL_INCREMENT,
            decay_level_increment: DEFAULT_DECAY_LEVEL_INCREMENT,
            decay_milliseconds: DEFAULT_DECAY_MILLISECONDS,
            release_level_increment: DEFAULT_RELEASE_LEVEL_INCREMENT,
            stage: Stage::Off,
            gate_hold: false,
            sustain_pedal: false,
            legato_is_enabled: false,
        }
    }

    /// Updates all envelope settings from the shared parameter block.
    pub fn set_parameters(&mut self, parameters: &EnvelopeParameters) {
        self.set_attack_milliseconds(parameters.attack_ms.load());
        self.set_decay_milliseconds(parameters.decay_ms.load());
        self.set_release_milliseconds(parameters.release_ms.load());
        self.set_sustain_level(parameters.sustain_level.load());
        self.set_sustain_pedal(parameters.sustain_pedal.load(Relaxed));
        self.set_amount(parameters.amount.load());
        self.set_is_inverted(parameters.is_inverted.load(Relaxed));
        self.set_legato_is_enabled(parameters.legato_is_enabled.load(Relaxed));
    }

    /// Generates the next envelope output sample, advancing the stage state machine.
    pub fn generate(&mut self) -> f32 {
        let envelope_output_value = self.next_value();
        envelope_output_value * self.amount
    }

    /// Checks and consumes the gate flag to trigger note-on or note-off transitions.
    pub fn check_gate(&mut self, gate_flag: &AtomicU8) {
        if self.set_gate(gate_flag.load(Relaxed)) {
            gate_flag.store(0, Relaxed);
        }
    }

    fn set_gate(&mut self, gate_active: u8) -> bool {
        match gate_active {
            1 => {
                self.gate_on();
                true
            }
            2 => {
                if self.sustain_pedal {
                    self.gate_hold = true;
                } else {
                    self.gate_off();
                }
                true
            }
            3 => {
                self.gate_off();
                true
            }
            _ => false,
        }
    }

    fn gate_on(&mut self) {
        if self.legato_is_enabled && self.stage != Stage::Off {
            return;
        }

        self.state_action(StageAction::Start);
    }

    fn gate_off(&mut self) {
        self.gate_hold = false;
        self.state_action(StageAction::Stop);
    }

    fn set_attack_milliseconds(&mut self, milliseconds: u32) {
        // Envelope attack time in ms is ≤ 10_000, within f32 precision (2²³ = 8_388_608)
        #[allow(clippy::cast_precision_loss)]
        let milliseconds_f32 = milliseconds as f32;
        let clamped_milliseconds = milliseconds_f32.max(self.milliseconds_per_sample);
        self.attack_level_increment = if self.is_inverted {
            self.level_increments_from_milliseconds(
                ENVELOPE_MAX_LEVEL,
                ENVELOPE_MIN_LEVEL,
                clamped_milliseconds,
            )
        } else {
            self.level_increments_from_milliseconds(
                ENVELOPE_MIN_LEVEL,
                ENVELOPE_MAX_LEVEL,
                clamped_milliseconds,
            )
        };
    }

    fn set_decay_milliseconds(&mut self, milliseconds: u32) {
        // Envelope decay time in ms is ≤ 10_000, within f32 precision (2²³ = 8_388_608)
        #[allow(clippy::cast_precision_loss)]
        let milliseconds_f32 = milliseconds as f32;
        let decay_ms_f32 = milliseconds_f32.max(self.milliseconds_per_sample);
        self.decay_milliseconds = decay_ms_f32;

        self.decay_level_increment = if self.is_inverted {
            self.level_increments_from_milliseconds(
                ENVELOPE_MIN_LEVEL,
                self.sustain_level,
                self.decay_milliseconds,
            )
        } else {
            self.level_increments_from_milliseconds(
                ENVELOPE_MAX_LEVEL,
                self.sustain_level,
                self.decay_milliseconds,
            )
        };
    }

    fn set_sustain_level(&mut self, level: f32) {
        if !(MIN_SUSTAIN_LEVEL..=MAX_SUSTAIN_LEVEL).contains(&level) {
            log::debug!(
                target: "synthesizer::modules::envelope",
                "set_sustain_level: level exceeded range (0.0-1.0) but was clamped: level: {level}"
            );
        }
        self.sustain_level = if self.is_inverted {
            MAX_SUSTAIN_LEVEL - level.clamp(0.0, 1.0)
        } else {
            level.clamp(0.0, 1.0)
        };

        self.decay_level_increment = if self.is_inverted {
            self.level_increments_from_milliseconds(
                ENVELOPE_MIN_LEVEL,
                self.sustain_level,
                self.decay_milliseconds,
            )
        } else {
            self.level_increments_from_milliseconds(
                ENVELOPE_MAX_LEVEL,
                self.sustain_level,
                self.decay_milliseconds,
            )
        };
    }

    fn set_sustain_pedal(&mut self, sustain_pedal: bool) {
        if sustain_pedal == self.sustain_pedal {
            return;
        }

        self.sustain_pedal = sustain_pedal;

        if !sustain_pedal && self.stage == Stage::Sustain {
            self.gate_off();
        }
    }

    fn set_release_milliseconds(&mut self, milliseconds: u32) {
        // Envelope release time in ms is ≤ 10_000, within f32 precision (2²³ = 8_388_608)
        #[allow(clippy::cast_precision_loss)]
        let milliseconds_f32 = milliseconds as f32;
        let clamped_milliseconds = milliseconds_f32.max(self.milliseconds_per_sample);

        self.release_level_increment = if self.is_inverted {
            self.level_increments_from_milliseconds(
                ENVELOPE_MIN_LEVEL,
                ENVELOPE_MAX_LEVEL,
                clamped_milliseconds,
            )
        } else {
            self.level_increments_from_milliseconds(
                ENVELOPE_MAX_LEVEL,
                ENVELOPE_MIN_LEVEL,
                clamped_milliseconds,
            )
        };
    }

    fn set_amount(&mut self, amount: f32) {
        if amount == 0.0 {
            self.state_action(StageAction::Stop);
        }
        self.amount = amount;
    }

    fn set_is_inverted(&mut self, is_inverted: bool) {
        if self.is_inverted != is_inverted {
            self.level = 1.0 - self.level;
        }
        self.is_inverted = is_inverted;
    }

    fn set_legato_is_enabled(&mut self, is_enabled: bool) {
        self.legato_is_enabled = is_enabled;
    }

    /// Returns whether the envelope is currently inverted.
    #[must_use]
    pub fn get_is_inverted(&self) -> bool {
        self.is_inverted
    }

    fn state_action(&mut self, action: StageAction) {
        match (action, self.stage) {
            (StageAction::Start, _) => {
                self.stage = Stage::Attack;
            }
            (StageAction::Stop, Stage::Off | Stage::Release) => {}
            (StageAction::Stop, _) => {
                self.stage = Stage::Release;
            }
            (StageAction::NextStage, Stage::Attack) => {
                self.stage = Stage::Decay;
            }
            (StageAction::NextStage, Stage::Decay) => {
                self.stage = Stage::Sustain;
            }
            (StageAction::NextStage, Stage::Release) => {
                self.level = if self.is_inverted {
                    ENVELOPE_MAX_LEVEL
                } else {
                    ENVELOPE_MIN_LEVEL
                };
                self.stage = Stage::Off;
            }
            (StageAction::NextStage, _) => {
                log::debug!(
                    target: "synthesizer::modules::envelope",
                    "state_action(): invalid state transition: state: {:?}, action: {:?}",
                    self.stage,
                    action
                );
            }
        }
    }

    fn next_value(&mut self) -> f32 {
        match self.stage {
            Stage::Off => self.level,
            Stage::Attack => self.attack_next_value(),
            Stage::Decay => self.decay_next_value(),
            Stage::Sustain => self.sustain_next_value(),
            Stage::Release => self.release_next_value(),
        }
    }

    fn attack_next_value(&mut self) -> f32 {
        if self.is_inverted {
            self.level -= self.attack_level_increment;
            if self.level <= ENVELOPE_MIN_LEVEL {
                self.level = ENVELOPE_MIN_LEVEL;
                self.state_action(StageAction::NextStage);
            }
            return self.level;
        }

        self.level += self.attack_level_increment;
        if self.level >= ENVELOPE_MAX_LEVEL {
            self.level = ENVELOPE_MAX_LEVEL;
            self.state_action(StageAction::NextStage);
        }

        self.level
    }

    fn decay_next_value(&mut self) -> f32 {
        if self.is_inverted {
            self.level += self.decay_level_increment;
            if self.level >= MAX_SUSTAIN_LEVEL {
                self.level = MAX_SUSTAIN_LEVEL;
                self.state_action(StageAction::NextStage);
            }

            return self.level;
        }

        self.level -= self.decay_level_increment;
        if self.level <= self.sustain_level {
            self.level = self.sustain_level;
            self.state_action(StageAction::NextStage);
        }

        self.level
    }

    fn sustain_next_value(&self) -> f32 {
        self.level
    }

    fn release_next_value(&mut self) -> f32 {
        if self.is_inverted {
            self.level += self.release_level_increment;
            if self.level >= ENVELOPE_MAX_LEVEL {
                self.level = ENVELOPE_MAX_LEVEL;
                self.state_action(StageAction::NextStage);
            }
            return self.level;
        }

        self.level -= self.release_level_increment;
        if self.level <= ENVELOPE_MIN_LEVEL {
            self.level = ENVELOPE_MIN_LEVEL;
            self.state_action(StageAction::NextStage);
        }

        self.level
    }

    fn level_increments_from_milliseconds(
        &self,
        current_level: f32,
        target_level: f32,
        milliseconds: f32,
    ) -> f32 {
        let range = target_level.max(current_level) - current_level.min(target_level);

        if milliseconds <= self.milliseconds_per_sample {
            return range;
        }

        range / (milliseconds / self.milliseconds_per_sample)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use accsyn_core::math::f32s_are_equal;

    #[test]
    fn new_returns_envelope_with_correct_default_values() {
        let sample_rate = 48000;
        let envelope = Envelope::new(sample_rate);

        assert_eq!(envelope.stage, Stage::Off);
        assert!(f32s_are_equal(envelope.level, ENVELOPE_MIN_LEVEL));
        assert_eq!(envelope.sample_rate, sample_rate);
        assert!(!envelope.is_inverted);
        assert!(f32s_are_equal(
            envelope.milliseconds_per_sample,
            0.020_833_3
        ));
        assert!(f32s_are_equal(
            envelope.sustain_level,
            DEFAULT_ENVELOPE_SUSTAIN_LEVEL
        ));
        assert!(f32s_are_equal(
            envelope.attack_level_increment,
            DEFAULT_ATTACK_LEVEL_INCREMENT
        ));
        assert!(f32s_are_equal(
            envelope.decay_level_increment,
            DEFAULT_DECAY_LEVEL_INCREMENT
        ));
        assert!(f32s_are_equal(
            envelope.release_level_increment,
            DEFAULT_RELEASE_LEVEL_INCREMENT
        ));
    }

    #[test]
    fn set_attack_milliseconds_stores_correct_attack_level_increment() {
        let sample_rate = 44100;
        let attack_ms = 100;
        let expected_increment = 0.000_226_7;

        let mut envelope = Envelope::new(sample_rate);
        envelope.set_attack_milliseconds(attack_ms);

        assert!(f32s_are_equal(
            envelope.attack_level_increment,
            expected_increment
        ));
    }

    #[test]
    fn set_decay_milliseconds_stores_correct_level_increment() {
        let sample_rate = 44100;
        let decay_ms = 100;
        let sustain_level = 0.5;
        let expected_increment = 0.000_113_3;

        let mut envelope = Envelope::new(sample_rate);
        envelope.set_sustain_level(sustain_level);
        envelope.set_decay_milliseconds(decay_ms);

        // This is just a test and this value will be kept in the f32 mantis size
        #[allow(clippy::cast_precision_loss)]
        let f32_decay_ms = decay_ms as f32;
        assert!(f32s_are_equal(envelope.decay_milliseconds, f32_decay_ms));
        assert!(f32s_are_equal(
            envelope.decay_level_increment,
            expected_increment
        ));
    }

    #[test]
    fn sustain_level_stores_correct_level_increment() {
        let sample_rate = 44100;
        let sustain_level = 0.9;
        let decay_ms = 20;
        let expected_increment = 0.000_113_3;

        let mut envelope = Envelope::new(sample_rate);
        envelope.set_decay_milliseconds(decay_ms);
        envelope.set_sustain_level(sustain_level);

        assert!(f32s_are_equal(envelope.sustain_level, sustain_level));
        assert!(f32s_are_equal(
            envelope.decay_level_increment,
            expected_increment
        ));
    }

    #[test]
    fn set_sustain_level_correctly_clamps_values_to_range() {
        let sample_rate = 192_000;
        let mut envelope = Envelope::new(sample_rate);

        envelope.set_sustain_level(f32::MIN);
        assert!(f32s_are_equal(envelope.sustain_level, MIN_SUSTAIN_LEVEL));

        envelope.set_sustain_level(f32::MAX);
        assert!(f32s_are_equal(envelope.sustain_level, MAX_SUSTAIN_LEVEL));
    }

    #[test]
    fn set_release_milliseconds_correctly_sets_level_increment() {
        let sample_rate = 48000;
        let release_ms = 30;
        let mut envelope = Envelope::new(sample_rate);
        let expected_increment = 0.000_694_4;

        envelope.set_release_milliseconds(release_ms);
        assert!(f32s_are_equal(
            envelope.release_level_increment,
            expected_increment
        ));
    }

    #[test]
    fn start_correctly_initiates_attack_stage_from_all_stages() {
        let mut envelope = Envelope::new(44100);

        envelope.stage = Stage::Off;
        envelope.gate_on();
        assert_eq!(envelope.stage, Stage::Attack);

        envelope.stage = Stage::Decay;
        envelope.gate_on();
        assert_eq!(envelope.stage, Stage::Attack);

        envelope.stage = Stage::Sustain;
        envelope.gate_on();
        assert_eq!(envelope.stage, Stage::Attack);

        envelope.stage = Stage::Release;
        envelope.gate_on();
        assert_eq!(envelope.stage, Stage::Attack);
    }

    #[test]
    fn stop_correctly_initiates_release_stage_from_all_valid_stages() {
        let mut envelope = Envelope::new(44100);

        envelope.stage = Stage::Attack;
        envelope.gate_off();
        assert_eq!(envelope.stage, Stage::Release);

        envelope.stage = Stage::Decay;
        envelope.gate_off();
        assert_eq!(envelope.stage, Stage::Release);

        envelope.stage = Stage::Sustain;
        envelope.gate_off();
        assert_eq!(envelope.stage, Stage::Release);
    }

    #[test]
    fn stop_correctly_does_not_transition_to_release_from_off_or_release() {
        let mut envelope = Envelope::new(44100);

        envelope.stage = Stage::Off;
        envelope.gate_off();
        assert_eq!(envelope.stage, Stage::Off);

        envelope.stage = Stage::Release;
        envelope.gate_off();
        assert_eq!(envelope.stage, Stage::Release);
    }

    #[test]
    fn attack_value_generation() {
        let sample_rate = 48000;
        let mut envelope = Envelope::new(sample_rate);
        let attack_ms = 100;
        envelope.set_attack_milliseconds(attack_ms);
        let expected_release_level_increment = 0.000_208_3;

        envelope.gate_on();
        assert_eq!(envelope.stage, Stage::Attack);
        assert!(f32s_are_equal(envelope.level, ENVELOPE_MIN_LEVEL));

        let first_value = envelope.generate();
        assert!(f32s_are_equal(
            first_value,
            ENVELOPE_MIN_LEVEL + expected_release_level_increment
        ));

        let second_value = envelope.generate();
        assert!(f32s_are_equal(
            second_value,
            first_value + expected_release_level_increment
        ));
    }

    #[test]
    fn decay_stage_returns_the_correctly_incremented_level() {
        let sample_rate = 48000;
        let mut envelope = Envelope::new(sample_rate);
        let decay_ms = 100;
        let sustain_level = 0.5;
        let expected_release_level_increment = 0.000_104_1;

        envelope.set_decay_milliseconds(decay_ms);
        envelope.set_sustain_level(sustain_level);
        envelope.stage = Stage::Decay;
        envelope.level = ENVELOPE_MAX_LEVEL;

        let first_value = envelope.generate();
        assert!(f32s_are_equal(
            first_value,
            ENVELOPE_MAX_LEVEL - expected_release_level_increment
        ));

        let second_value = envelope.generate();
        assert!(f32s_are_equal(
            second_value,
            first_value - expected_release_level_increment
        ));
    }

    #[test]
    fn sustain_stage_correctly_returns_sustain_level_continuously() {
        let mut envelope = Envelope::new(44100);
        let sustain_level = 0.7;
        envelope.set_sustain_level(sustain_level);
        envelope.level = sustain_level;
        envelope.stage = Stage::Sustain;

        for _ in 0..100 {
            let value = envelope.generate();
            assert!(f32s_are_equal(value, sustain_level));
        }
    }

    #[test]
    fn release_stage_returns_the_correctly_incremented_level() {
        let sample_rate = 44100;
        let release_ms = 100;
        let start_level = 0.8;
        let expected_release_level_increment = 0.000_226_7;

        let mut envelope = Envelope::new(sample_rate);
        envelope.set_release_milliseconds(release_ms);
        envelope.stage = Stage::Release;
        envelope.level = start_level;

        let first_value = envelope.generate();
        assert!(f32s_are_equal(
            first_value,
            start_level - expected_release_level_increment
        ));

        let second_value = envelope.generate();
        assert!(f32s_are_equal(
            second_value,
            first_value - expected_release_level_increment
        ));
    }

    #[test]
    fn off_stage_correctly_returns_min_level_continuously() {
        let mut envelope = Envelope::new(44100);
        envelope.stage = Stage::Off;
        envelope.level = ENVELOPE_MIN_LEVEL;

        for _ in 0..100 {
            let value = envelope.generate();
            assert!(f32s_are_equal(value, ENVELOPE_MIN_LEVEL));
        }
    }

    #[test]
    fn zero_millisecond_attack_correctly_immediately_transitions_to_decay() {
        let mut envelope = Envelope::new(44100);
        envelope.set_attack_milliseconds(0);
        envelope.gate_on();

        let value = envelope.generate();
        assert!(f32s_are_equal(value, ENVELOPE_MAX_LEVEL));
        assert_eq!(envelope.stage, Stage::Decay);
    }

    #[test]
    fn zero_millisecond_decay_correctly_immediately_transitions_to_sustain() {
        let mut envelope = Envelope::new(44100);
        let sustain_level = 0.5;
        envelope.set_sustain_level(sustain_level);
        envelope.set_decay_milliseconds(0);
        envelope.level = ENVELOPE_MAX_LEVEL;
        envelope.stage = Stage::Decay;

        let value = envelope.generate();
        assert!(f32s_are_equal(value, sustain_level));
        assert_eq!(envelope.stage, Stage::Sustain);
    }

    #[test]
    fn zero_millisecond_release_correctly_immediately_transitions_to_off() {
        let mut envelope = Envelope::new(44100);
        envelope.set_release_milliseconds(0);
        envelope.stage = Stage::Release;
        envelope.level = 0.8;

        let value = envelope.generate();
        assert!(f32s_are_equal(value, ENVELOPE_MIN_LEVEL));
        assert_eq!(envelope.stage, Stage::Off);
    }

    #[test]
    fn level_increments_from_milliseconds_correctly_returns_zero_when_current_and_target_levels_are_equal()
     {
        let envelope = Envelope::new(44100);
        let increment = envelope.level_increments_from_milliseconds(0.5, 0.5, 100.0);

        assert!(f32s_are_equal(increment, 0.0));
    }

    #[test]
    fn envelope_correctly_inverts_levels_when_in_inverted_mode() {
        let mut envelope = Envelope::new(44100);
        envelope.is_inverted = false;

        let pre_invert_expected_result = 0.0;
        let pre_invert_result = envelope.generate();
        assert!(f32s_are_equal(
            pre_invert_result,
            pre_invert_expected_result
        ));

        envelope.set_is_inverted(true);

        let post_invert_expected_result = 1.0;
        let post_invert_result = envelope.generate();
        assert!(f32s_are_equal(
            post_invert_result,
            post_invert_expected_result
        ));
    }

    #[test]
    fn envelope_correctly_returns_non_inverted_levels_when_switching_back_to_non_inverted_mode() {
        let mut envelope = Envelope::new(44100);
        envelope.is_inverted = true;

        let pre_invert_expected_result = 0.0;
        let pre_invert_result = envelope.generate();
        assert!(
            f32s_are_equal(pre_invert_result, pre_invert_expected_result),
            "pre invert result: {pre_invert_result}"
        );

        envelope.set_is_inverted(false);

        let return_to_not_inverted_expected_result = 1.0;
        let return_to_not_inverted_result = envelope.generate();
        assert!(f32s_are_equal(
            return_to_not_inverted_result,
            return_to_not_inverted_expected_result
        ));
    }

    #[test]
    fn envelope_correctly_rejects_invalid_next_stage_transition() {
        let mut envelope = Envelope::new(44100);
        envelope.stage = Stage::Sustain;
        envelope.state_action(StageAction::NextStage);
        assert_eq!(envelope.stage, Stage::Sustain);
    }

    #[test]
    fn envelope_correctly_rejects_invalid_stop_action() {
        let mut envelope = Envelope::new(44100);
        envelope.stage = Stage::Off;
        envelope.state_action(StageAction::Stop);
        assert_eq!(envelope.stage, Stage::Off);
    }

    #[test]
    fn envelope_correctly_transitions_through_all_stages() {
        let sample_rate = 44100;
        let mut envelope = Envelope::new(sample_rate);
        envelope.set_attack_milliseconds(10);
        envelope.set_decay_milliseconds(10);
        envelope.set_sustain_level(0.5);
        envelope.set_release_milliseconds(10);

        // Before the first note
        assert_eq!(envelope.stage, Stage::Off);
        assert!(f32s_are_equal(envelope.level, ENVELOPE_MIN_LEVEL));

        // Midi Note Start
        envelope.gate_on();
        assert_eq!(envelope.stage, Stage::Attack);
        while envelope.stage == Stage::Attack {
            envelope.generate();
        }

        // Transition to decay stage
        assert_eq!(envelope.stage, Stage::Decay);
        assert!(f32s_are_equal(envelope.level, ENVELOPE_MAX_LEVEL));
        while envelope.stage == Stage::Decay {
            envelope.generate();
        }

        // Transition to sustain stage
        assert_eq!(envelope.stage, Stage::Sustain);
        assert!(f32s_are_equal(envelope.level, envelope.sustain_level));
        for _ in 0..100 {
            envelope.generate();
            assert_eq!(envelope.stage, Stage::Sustain);
        }

        // Midi Note Stop
        envelope.gate_off();

        // Transition to release stage
        assert_eq!(envelope.stage, Stage::Release);
        while envelope.stage == Stage::Release {
            envelope.generate();
        }

        // Transition back to the Off stage
        assert_eq!(envelope.stage, Stage::Off);
        assert!(f32s_are_equal(envelope.level, ENVELOPE_MIN_LEVEL));
    }

    #[test]
    fn assign_from_clamps_out_of_range_attack_ms() {
        let live = EnvelopeParameters::default();
        let preset = EnvelopeParameters::default();
        preset.attack_ms.store(u32::MAX);

        live.assign_from(&preset);

        assert_eq!(live.attack_ms.load(), MAX_ATTACK_MILLISECONDS);
    }

    #[test]
    fn assign_from_clamps_below_range_attack_ms() {
        let live = EnvelopeParameters::default();
        let preset = EnvelopeParameters::default();
        preset.attack_ms.store(0);

        live.assign_from(&preset);

        assert_eq!(live.attack_ms.load(), MIN_ATTACK_MILLISECONDS);
    }

    #[test]
    fn assign_from_clamps_out_of_range_decay_ms() {
        let live = EnvelopeParameters::default();
        let preset = EnvelopeParameters::default();
        preset.decay_ms.store(u32::MAX);

        live.assign_from(&preset);

        assert_eq!(live.decay_ms.load(), MAX_DECAY_MILLISECONDS);
    }

    #[test]
    fn assign_from_clamps_out_of_range_release_ms() {
        let live = EnvelopeParameters::default();
        let preset = EnvelopeParameters::default();
        preset.release_ms.store(u32::MAX);

        live.assign_from(&preset);

        assert_eq!(live.release_ms.load(), MAX_RELEASE_MILLISECONDS);
    }

    #[test]
    fn sustain_pedal_held_defers_gate_off_via_set_gate_until_pedal_released() {
        let mut envelope = Envelope::new(44100);
        envelope.set_sustain_pedal(true);
        envelope.stage = Stage::Sustain;

        let consumed = envelope.set_gate(2); // gate-off event
        assert!(consumed, "set_gate should report the event was consumed");
        assert!(
            envelope.gate_hold,
            "gate-off while the pedal is held should set gate_hold instead of releasing"
        );
        assert_eq!(
            envelope.stage,
            Stage::Sustain,
            "should remain in Sustain while the pedal is held"
        );

        envelope.set_sustain_pedal(false);
        assert_eq!(
            envelope.stage,
            Stage::Release,
            "releasing the pedal after a deferred gate-off should trigger the release stage"
        );
    }

    #[test]
    fn sustain_pedal_released_while_not_in_sustain_does_not_force_a_release() {
        let mut envelope = Envelope::new(44100);
        envelope.set_sustain_pedal(true);
        envelope.stage = Stage::Attack;

        envelope.set_sustain_pedal(false);

        assert_eq!(
            envelope.stage,
            Stage::Attack,
            "releasing the pedal outside of Sustain should not interrupt the current stage"
        );
    }

    #[test]
    fn set_is_inverted_mid_attack_flips_the_current_level_and_attack_still_completes() {
        let mut envelope = Envelope::new(44100);
        envelope.set_attack_milliseconds(100);
        envelope.gate_on();

        let mut level_before_invert = 0.0;
        for _ in 0..10 {
            level_before_invert = envelope.generate();
        }
        assert_eq!(envelope.stage, Stage::Attack);

        envelope.set_is_inverted(true);
        let expected_level_after_invert = 1.0 - level_before_invert;
        assert!(f32s_are_equal(envelope.level, expected_level_after_invert));

        // The attack increment was computed for non-inverted mode before the flip; inverting
        // mid-stage does not recompute it, so the (now-inverted) attack stage counts back down
        // toward ENVELOPE_MIN_LEVEL using that same increment rather than climbing further.
        while envelope.stage == Stage::Attack {
            envelope.generate();
        }
        assert_eq!(envelope.stage, Stage::Decay);
        assert!(f32s_are_equal(envelope.level, ENVELOPE_MIN_LEVEL));
    }

    #[test]
    fn assign_from_preserves_in_range_attack_ms() {
        let live = EnvelopeParameters::default();
        let preset = EnvelopeParameters::default();
        let in_range_attack_ms = 250;
        preset.attack_ms.store(in_range_attack_ms);

        live.assign_from(&preset);

        assert_eq!(live.attack_ms.load(), in_range_attack_ms);
    }
}
