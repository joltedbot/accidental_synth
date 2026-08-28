use crate::modules::effects::EffectParameters;
use crate::modules::envelope::{EnvelopeParameters, MAX_ATTACK_MILLISECONDS, MAX_DECAY_MILLISECONDS, MAX_RELEASE_MILLISECONDS, MIN_ATTACK_MILLISECONDS, MIN_DECAY_MILLISECONDS, MIN_RELEASE_MILLISECONDS};
use crate::modules::lfo::LfoParameters;
use crate::modules::oscillator::OscillatorParameters;
use crate::synthesizer::ModuleParameters;
use crate::synthesizer::clock::ClockParameters;
use crate::synthesizer::patch_format_structs::{
    PatchEffect, PatchEnvelope, PatchFilter, PatchKeyboard, PatchLfo, PatchMixer, PatchOscillator,
};
use accsyn_core::effects::EffectIndex;
use accsyn_core::parameter_types::{
    Balance, BiPolarNormalizedValue, Cents, Hertz, LfoRange, Milliseconds, NormalizedValue,
    PitchBend, PortamentoBuffers, Semitones,
};
use accsyn_core::synth_events::{EnvelopeIndex, LfoIndex, OscillatorIndex};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicU16};
use strum::IntoEnumIterator;

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PatchSnapShot {
    oscillator: HashMap<String, PatchOscillator>,
    keyboard: PatchKeyboard,
    mixer: PatchMixer,
    filter: PatchFilter,
    envelope: HashMap<String, PatchEnvelope>,
    lfo: HashMap<String, PatchLfo>,
    effect: HashMap<String, PatchEffect>,
}

impl PatchSnapShot {
    pub fn new(module_parameters: &ModuleParameters) -> Self {
        log::debug!(target: "patch::format", "Constructing New Patch Snapshot from Module Parameters");
        let keyboard = PatchKeyboard::assign_from(&module_parameters.keyboard);
        let mixer = PatchMixer::assign_from(&module_parameters.mixer);
        let filter = PatchFilter::assign_from(&module_parameters.filter);
        let oscillators = patch_oscillators_from_module_oscillators(&module_parameters.oscillators);
        let envelopes = patch_envelopes_from_module_envelopes(&module_parameters.envelopes);
        let lfos = patch_lfos_from_module_lfos(&module_parameters.lfos);
        let effects = patch_effects_from_module_effects(&module_parameters.effects);

        Self {
            oscillator: oscillators,
            keyboard,
            mixer,
            filter,
            envelope: envelopes,
            lfo: lfos,
            effect: effects,
        }
    }
}

pub fn create_module_parameters(patch: &PatchSnapShot) -> ModuleParameters {
    log::debug!(target: "patch::format", "Constructing ModuleParameters struct from Patch Snapshot");
    let keyboard = PatchKeyboard::assign_to(&patch.keyboard);
    let mixer = PatchMixer::assign_to(&patch.mixer);
    let filter = PatchFilter::assign_to(&patch.filter);
    let oscillators = patch_oscillators_to_module_oscillators(&patch.oscillator);
    let envelopes = patch_envelopes_to_module_envelopes(&patch.envelope);
    let lfos = patch_lfos_to_module_lfos(&patch.lfo);
    let effects = patch_effects_to_module_effects(&patch.effect);

    ModuleParameters {
        oscillators,
        keyboard,
        mixer,
        filter,
        envelopes,
        lfos,
        effects,
        clock: ClockParameters::default(),
    }
}

fn patch_effects_from_module_effects(
    module_effects: &Vec<EffectParameters>,
) -> HashMap<String, PatchEffect> {
    let mut effects = HashMap::new();

    for effect in module_effects {
        let Some(name) = EffectIndex::from_i32(effect.index.load(Relaxed)) else {
            continue;
        };
        let parameters = PatchEffect::assign_from(effect);
        effects.insert(name.to_string(), parameters);
    }

    effects
}

fn patch_effects_to_module_effects(
    patch_effects: &HashMap<String, PatchEffect>,
) -> Vec<EffectParameters> {
    let mut effects = vec![];
    for index in EffectIndex::iter() {
        let effect = create_effect_parameters(
            index,
            patch_effects
                .get(&index.to_string())
                .copied()
                .unwrap_or_default(),
        );
        effects.push(effect);
    }

    effects
}

fn create_effect_parameters(effect: EffectIndex, parameters: PatchEffect) -> EffectParameters {
    let mut effect_parameters = [
        NormalizedValue::default(),
        NormalizedValue::default(),
        NormalizedValue::default(),
        NormalizedValue::default(),
    ];

    for (index, value) in parameters.parameters.iter().enumerate() {
        effect_parameters[index] = NormalizedValue::new(*value);
    }

    EffectParameters {
        index: AtomicI32::new(effect as i32),
        is_enabled: AtomicBool::new(parameters.is_enabled),
        parameters: effect_parameters,
    }
}

fn patch_oscillators_from_module_oscillators(
    module_oscillators: &[OscillatorParameters; 4],
) -> HashMap<String, PatchOscillator> {
    let mut oscillators = HashMap::new();

    for oscillator in module_oscillators {
        let Some(name) = OscillatorIndex::from_i32(oscillator.index.load(Relaxed)) else {
            continue;
        };
        let parameters = PatchOscillator::assign_from(oscillator);
        oscillators.insert(name.to_string(), parameters);
    }

    oscillators
}

fn patch_oscillators_to_module_oscillators(
    patch_oscillators: &HashMap<String, PatchOscillator>,
) -> [OscillatorParameters; 4] {
    let sub_parameters = patch_oscillators
        .get(&OscillatorIndex::Sub.to_string())
        .copied()
        .unwrap_or_default();
    let one_parameters = patch_oscillators
        .get(&OscillatorIndex::One.to_string())
        .copied()
        .unwrap_or_default();
    let two_parameters = patch_oscillators
        .get(&OscillatorIndex::Two.to_string())
        .copied()
        .unwrap_or_default();
    let three_parameters = patch_oscillators
        .get(&OscillatorIndex::Three.to_string())
        .copied()
        .unwrap_or_default();

    let sub_oscillator = create_oscillator_parameters(OscillatorIndex::Sub, sub_parameters);
    let oscillator1 = create_oscillator_parameters(OscillatorIndex::One, one_parameters);
    let oscillator2 = create_oscillator_parameters(OscillatorIndex::Two, two_parameters);
    let oscillator3 = create_oscillator_parameters(OscillatorIndex::Three, three_parameters);

    [sub_oscillator, oscillator1, oscillator2, oscillator3]
}

fn create_oscillator_parameters(
    oscillator: OscillatorIndex,
    parameters: PatchOscillator,
) -> OscillatorParameters {
    OscillatorParameters {
        index: AtomicI32::new(oscillator as i32),
        fine_tune: Cents::new(parameters.fine_tune),
        course_tune: Semitones::new(parameters.course_tune),
        pitch_bend: PitchBend::new(parameters.pitch_bend),
        shape_parameter1: NormalizedValue::new(parameters.shape_parameter1),
        shape_parameter2: NormalizedValue::new(parameters.shape_parameter2),
        wave_shape_index: AtomicU8::new(parameters.wave_shape_index),
        gate_flag: AtomicBool::new(false),
        key_sync_enabled: AtomicBool::new(parameters.key_sync_enabled),
        hard_sync_enabled: AtomicBool::new(parameters.hard_sync_enabled),
        portamento_enabled: AtomicBool::new(parameters.portamento_enabled),
        portamento_time: PortamentoBuffers::new(parameters.portamento_time),
        clipper_boost: AtomicU8::new(parameters.clipper_boost),
        pitch_envelope_amount: BiPolarNormalizedValue::new(parameters.pitch_envelope_amount),
    }
}

fn patch_envelopes_from_module_envelopes(
    module_envelopes: &[EnvelopeParameters; 3],
) -> HashMap<String, PatchEnvelope> {
    let mut envelopes = HashMap::new();

    for envelope in module_envelopes {
        let Some(name) = EnvelopeIndex::from_i32(envelope.index.load(Relaxed)) else {
            continue;
        };
        let parameters = PatchEnvelope::assign_from(envelope);
        envelopes.insert(name.to_string(), parameters);
    }

    envelopes
}

fn patch_envelopes_to_module_envelopes(
    patch_envelopes: &HashMap<String, PatchEnvelope>,
) -> [EnvelopeParameters; 3] {
    let amp_parameters = patch_envelopes
        .get(&EnvelopeIndex::Amp.to_string())
        .copied()
        .unwrap_or_default();
    let filter_parameters = patch_envelopes
        .get(&EnvelopeIndex::Filter.to_string())
        .copied()
        .unwrap_or_default();
    let pitch_parameters = patch_envelopes
        .get(&EnvelopeIndex::Pitch.to_string())
        .copied()
        .unwrap_or_default();

    let amp_envelope = create_envelope_parameters(EnvelopeIndex::Amp, amp_parameters);
    let filter_envelope = create_envelope_parameters(EnvelopeIndex::Filter, filter_parameters);
    let pitch_envelope = create_envelope_parameters(EnvelopeIndex::Pitch, pitch_parameters);

    [amp_envelope, filter_envelope, pitch_envelope]
}

fn create_envelope_parameters(
    envelope: EnvelopeIndex,
    parameters: PatchEnvelope,
) -> EnvelopeParameters {
    EnvelopeParameters {
        index: AtomicI32::new(envelope as i32),
        attack_ms: Milliseconds::new(parameters.attack_ms.clamp(MIN_ATTACK_MILLISECONDS, MAX_ATTACK_MILLISECONDS)),
        decay_ms: Milliseconds::new(parameters.decay_ms.clamp(MIN_DECAY_MILLISECONDS, MAX_DECAY_MILLISECONDS)),
        release_ms: Milliseconds::new(parameters.release_ms.clamp(MIN_RELEASE_MILLISECONDS, MAX_RELEASE_MILLISECONDS)),
        sustain_level: NormalizedValue::new(parameters.sustain_level),
        amount: NormalizedValue::new(parameters.amount),
        sustain_pedal: AtomicBool::new(parameters.sustain_pedal),
        is_inverted: AtomicBool::new(parameters.is_inverted),
        gate_flag: AtomicU8::default(),
    }
}

fn patch_lfos_from_module_lfos(module_lfos: &[LfoParameters; 2]) -> HashMap<String, PatchLfo> {
    let mut lfos = HashMap::new();

    for lfo in module_lfos {
        let Some(name) = LfoIndex::from_i32(lfo.index.load(Relaxed)) else {
            continue;
        };
        let parameters = PatchLfo::assign_from(lfo);
        lfos.insert(name.to_string(), parameters);
    }

    lfos
}

fn patch_lfos_to_module_lfos(patch_lfos: &HashMap<String, PatchLfo>) -> [LfoParameters; 2] {
    let modwheel_parameters = patch_lfos
        .get(&LfoIndex::ModWheel.to_string())
        .copied()
        .unwrap_or_default();
    let filter_parameters = patch_lfos
        .get(&LfoIndex::Filter.to_string())
        .copied()
        .unwrap_or_default();

    let modwheel_lfo = create_lfo_parameters(LfoIndex::ModWheel, modwheel_parameters);
    let filter_lfo = create_lfo_parameters(LfoIndex::Filter, filter_parameters);

    [modwheel_lfo, filter_lfo]
}

fn create_lfo_parameters(lfo: LfoIndex, parameters: PatchLfo) -> LfoParameters {
    LfoParameters {
        index: AtomicI32::new(lfo as i32),
        frequency: Hertz::new(parameters.frequency),
        synced_frequency: Hertz::new(parameters.synced_frequency),
        sync_triggered: AtomicBool::new(false),
        thirty_second_notes: AtomicU16::new(parameters.thirty_second_notes),
        clock_synced: AtomicBool::new(parameters.clock_synced),
        key_synced: AtomicBool::new(parameters.key_synced),
        center_value: Balance::new(parameters.center_value),
        range: LfoRange::new(parameters.range),
        phase: NormalizedValue::new(parameters.phase),
        wave_shape: AtomicU8::new(parameters.wave_shape),
        reset: AtomicBool::new(false),
        gate_flag: AtomicBool::new(false),
    }
}
