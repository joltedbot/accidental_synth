use crate::modules::effects::{EffectParameters, PARAMETERS_PER_EFFECT};
use crate::modules::envelope::EnvelopeParameters;
use crate::modules::filter::FilterParameters;
use crate::modules::lfo::LfoParameters;
use crate::modules::oscillator::OscillatorParameters;
use crate::synthesizer::{KeyboardParameters, MixerParameters, QuadMixerInput};
use accsyn_core::parameter_types::{Balance, FilterPoles, Hertz, NormalizedValue, VelocityCurve};
use accsyn_core::synth_events::OscillatorIndex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8};

#[derive(Debug, Copy, Clone, Default, Serialize, Deserialize)]
pub(crate) struct PatchOscillator {
    pub(crate) fine_tune: i8,
    pub(crate) course_tune: i8,
    pub(crate) pitch_bend: i16,
    pub(crate) shape_parameter1: f32,
    pub(crate) shape_parameter2: f32,
    pub(crate) wave_shape_index: u8,
    pub(crate) key_sync_enabled: bool,
    pub(crate) hard_sync_enabled: bool,
    pub(crate) portamento_enabled: bool,
    pub(crate) portamento_time: u16,
    pub(crate) clipper_boost: u8,
    pub(crate) pitch_envelope_amount: f32,
}

impl PatchOscillator {
    pub(crate) fn assign_from(oscillator: &OscillatorParameters) -> Self {
        log::debug!(target: "patch::format", "PatchOscillator assign_from(OscillatorParameters)");
        Self {
            fine_tune: oscillator.fine_tune.load(),
            course_tune: oscillator.course_tune.load(),
            pitch_bend: oscillator.pitch_bend.load(),
            shape_parameter1: oscillator.shape_parameter1.load(),
            shape_parameter2: oscillator.shape_parameter2.load(),
            wave_shape_index: oscillator.wave_shape_index.load(Relaxed),
            key_sync_enabled: oscillator.key_sync_enabled.load(Relaxed),
            hard_sync_enabled: oscillator.hard_sync_enabled.load(Relaxed),
            portamento_enabled: oscillator.portamento_enabled.load(Relaxed),
            portamento_time: oscillator.portamento_time.load(),
            clipper_boost: oscillator.clipper_boost.load(Relaxed),
            pitch_envelope_amount: oscillator.pitch_envelope_amount.load(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct PatchKeyboard {
    mod_wheel_amount: f32,
    aftertouch_amount: f32,
    velocity_curve: f32,
    polarity_flipped: bool,
    pitch_bend_range: u8,
}

impl PatchKeyboard {
    pub(crate) fn assign_from(keyboard: &KeyboardParameters) -> Self {
        log::debug!(target: "patch::format", "PatchKeyboard assign_from(KeyboardParameters)");
        Self {
            mod_wheel_amount: keyboard.mod_wheel_amount.load(),
            aftertouch_amount: keyboard.aftertouch_amount.load(),
            velocity_curve: keyboard.velocity_curve.load(),
            polarity_flipped: keyboard.polarity_flipped.load(Relaxed),
            pitch_bend_range: keyboard.pitch_bend_range.load(Relaxed),
        }
    }

    pub(crate) fn assign_to(&self) -> KeyboardParameters {
        log::debug!(target: "patch::format", "PatchKeyboard assign_to(KeyboardParameters)");
        KeyboardParameters {
            mod_wheel_amount: NormalizedValue::new(self.mod_wheel_amount),
            aftertouch_amount: NormalizedValue::new(self.aftertouch_amount),
            velocity_curve: VelocityCurve::new(self.velocity_curve),
            polarity_flipped: AtomicBool::new(self.polarity_flipped),
            pitch_bend_range: AtomicU8::new(self.pitch_bend_range),
        }
    }
}

#[derive(Debug, Copy, Clone, Default, Serialize, Deserialize)]
pub(crate) struct PatchMixerInput {
    pub level: f32,
    pub balance: f32,
    pub is_muted: bool,
}

impl PatchMixerInput {
    pub(crate) fn assign_from(mixer_input: &QuadMixerInput) -> Self {
        log::debug!(target: "patch::format", "PatchMixerInput assign_from(QuadMixerInput)");
        Self {
            level: mixer_input.level.load(),
            balance: mixer_input.balance.load(),
            is_muted: mixer_input.is_muted.load(Relaxed),
        }
    }

    fn assign_to(&self, index: OscillatorIndex) -> QuadMixerInput {
        log::debug!(target: "patch::format", "PatchMixerInput assign_to(QuadMixerInput)");
        QuadMixerInput {
            index: AtomicI32::new(index as i32),
            level: NormalizedValue::new(self.level),
            balance: Balance::new(self.balance),
            is_muted: AtomicBool::new(self.is_muted),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct PatchMixerOutput {
    level: f32,
    balance: f32,
    is_muted: bool,
    soft_clip_is_enabled: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct PatchMixer {
    output: PatchMixerOutput,
    oscillator: HashMap<String, PatchMixerInput>,
}

impl PatchMixer {
    pub(crate) fn assign_from(mixer: &MixerParameters) -> Self {
        log::debug!(target: "patch::format", "PatchMixer assign_from(MixerParameters)");
        let output = PatchMixerOutput {
            level: mixer.level.load(),
            balance: mixer.balance.load(),
            is_muted: mixer.is_muted.load(Relaxed),
            soft_clip_is_enabled: mixer.soft_clip_is_enabled.load(Relaxed),
        };

        let mut oscillator = HashMap::new();

        for input in &mixer.quad_mixer_inputs {
            let Some(name) = OscillatorIndex::from_i32(input.index.load(Relaxed)) else {
                continue;
            };
            let parameters = PatchMixerInput::assign_from(input);
            oscillator.insert(name.to_string(), parameters);
        }

        Self { output, oscillator }
    }

    pub(crate) fn assign_to(&self) -> MixerParameters {
        log::debug!(target: "patch::format", "PatchMixer assign_to(MixerParameters)");

        let sub_parameters = self
            .oscillator
            .get(&OscillatorIndex::Sub.to_string())
            .copied()
            .unwrap_or_default();
        let one_parameters = self
            .oscillator
            .get(&OscillatorIndex::One.to_string())
            .copied()
            .unwrap_or_default();
        let two_parameters = self
            .oscillator
            .get(&OscillatorIndex::Two.to_string())
            .copied()
            .unwrap_or_default();
        let three_parameters = self
            .oscillator
            .get(&OscillatorIndex::Three.to_string())
            .copied()
            .unwrap_or_default();

        let sub_oscillator = sub_parameters.assign_to(OscillatorIndex::Sub);
        let oscillator1 = one_parameters.assign_to(OscillatorIndex::One);
        let oscillator2 = two_parameters.assign_to(OscillatorIndex::Two);
        let oscillator3 = three_parameters.assign_to(OscillatorIndex::Three);

        let quad_mixer_inputs = [sub_oscillator, oscillator1, oscillator2, oscillator3];

        MixerParameters {
            level: NormalizedValue::new(self.output.level),
            balance: Balance::new(self.output.balance),
            is_muted: AtomicBool::new(self.output.is_muted),
            soft_clip_is_enabled: AtomicBool::new(self.output.soft_clip_is_enabled),
            quad_mixer_inputs,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct PatchFilter {
    cutoff_frequency: f32,
    resonance: f32,
    filter_poles: u8,
    key_tracking_amount: f32,
}

impl PatchFilter {
    pub(crate) fn assign_from(filter: &FilterParameters) -> Self {
        log::debug!(target: "patch::format", "PatchFilter assign_from(FilterParameters)");
        Self {
            cutoff_frequency: filter.cutoff_frequency.load(),
            resonance: filter.resonance.load(),
            filter_poles: filter.filter_poles.load(),
            key_tracking_amount: filter.key_tracking_amount.load(),
        }
    }

    pub(crate) fn assign_to(&self) -> FilterParameters {
        log::debug!(target: "patch::format", "PatchFilter assign_to(FilterParameters)");
        FilterParameters {
            cutoff_frequency: Hertz::new(self.cutoff_frequency),
            resonance: NormalizedValue::new(self.resonance),
            filter_poles: FilterPoles::new(self.filter_poles),
            key_tracking_amount: NormalizedValue::new(self.key_tracking_amount),
            current_note_number: AtomicU8::default(),
        }
    }
}

#[derive(Debug, Default, Copy, Clone, Serialize, Deserialize)]
pub(crate) struct PatchEnvelope {
    pub(crate) attack_ms: u32,
    pub(crate) decay_ms: u32,
    pub(crate) release_ms: u32,
    pub(crate) sustain_level: f32,
    pub(crate) amount: f32,
    pub(crate) sustain_pedal: bool,
    pub(crate) is_inverted: bool,
}

impl PatchEnvelope {
    pub(crate) fn assign_from(envelopes: &EnvelopeParameters) -> Self {
        log::debug!(target: "patch::format", "PatchEnvelope assign_from(EnvelopeParameters)");
        Self {
            attack_ms: envelopes.attack_ms.load(),
            decay_ms: envelopes.decay_ms.load(),
            release_ms: envelopes.release_ms.load(),
            sustain_level: envelopes.sustain_level.load(),
            amount: envelopes.amount.load(),
            sustain_pedal: envelopes.sustain_pedal.load(Relaxed),
            is_inverted: envelopes.is_inverted.load(Relaxed),
        }
    }
}

#[derive(Debug, Copy, Clone, Default, Serialize, Deserialize)]
pub(crate) struct PatchLfo {
    pub(crate) frequency: f32,
    pub(crate) synced_frequency: f32,
    pub(crate) thirty_second_notes: u16,
    pub(crate) clock_synced: bool,
    pub(crate) key_synced: bool,
    pub(crate) center_value: f32,
    pub(crate) range: f32,
    pub(crate) phase: f32,
    pub(crate) wave_shape: u8,
}

impl PatchLfo {
    pub(crate) fn assign_from(lfo: &LfoParameters) -> Self {
        log::debug!(target: "patch::format", "PatchLfo assign_from(LfoParameters)");
        Self {
            frequency: lfo.frequency.load(),
            synced_frequency: lfo.synced_frequency.load(),
            thirty_second_notes: lfo.thirty_second_notes.load(Relaxed),
            clock_synced: lfo.clock_synced.load(Relaxed),
            key_synced: lfo.key_synced.load(Relaxed),
            center_value: lfo.center_value.load(),
            range: lfo.range.load(),
            phase: lfo.phase.load(),
            wave_shape: lfo.wave_shape.load(Relaxed),
        }
    }
}

#[derive(Debug, Copy, Clone, Default, Serialize, Deserialize)]
pub(crate) struct PatchEffect {
    pub(crate) is_enabled: bool,
    pub(crate) parameters: [f32; PARAMETERS_PER_EFFECT],
}

impl PatchEffect {
    pub(crate) fn assign_from(effects: &EffectParameters) -> Self {
        log::debug!(target: "patch::format", "PatchEffect assign_from(EffectParameters)");
        Self {
            is_enabled: effects.is_enabled.load(Relaxed),
            parameters: [
                effects.parameters[0].load(),
                effects.parameters[1].load(),
                effects.parameters[2].load(),
                effects.parameters[3].load(),
            ],
        }
    }
}
