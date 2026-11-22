use crate::modules::effects::EffectParameters;
use crate::modules::envelope::{
    EnvelopeParameters, MAX_ATTACK_MILLISECONDS, MAX_DECAY_MILLISECONDS, MAX_RELEASE_MILLISECONDS,
    MIN_ATTACK_MILLISECONDS, MIN_DECAY_MILLISECONDS, MIN_RELEASE_MILLISECONDS,
};
use crate::modules::lfo::LfoParameters;
use crate::modules::oscillator::OscillatorParameters;
use crate::synthesizer::ModuleParameters;
use crate::synthesizer::patch_format_structs::{
    PatchEffect, PatchEnvelope, PatchFilter, PatchKeyboard, PatchLfo, PatchMixer, PatchModMatrix,
    PatchOscillator,
};
use accsyn_core::defaults::Defaults;
use accsyn_core::effects::EffectIndex;
use accsyn_core::parameter_types::{
    Balance, BiPolarNormalizedValue, Cents, Hertz, LfoRange, Milliseconds, NormalizedValue,
    PitchBend, PortamentoBuffers, Semitones,
};
use accsyn_core::synth_events::{EnvelopeIndex, LfoIndex, OscillatorIndex};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicU16};
use strum::{EnumCount, IntoEnumIterator};

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PatchSnapShot {
    oscillator: IndexMap<String, PatchOscillator>,
    keyboard: PatchKeyboard,
    mixer: PatchMixer,
    filter: PatchFilter,
    envelope: IndexMap<String, PatchEnvelope>,
    lfo: IndexMap<String, PatchLfo>,
    mod_matrix: PatchModMatrix,
    effect: IndexMap<String, PatchEffect>,
}

impl PatchSnapShot {
    pub fn new(module_parameters: &ModuleParameters) -> Self {
        log::debug!(target: "patch::format", "Constructing New Patch Snapshot from Module Parameters");
        let keyboard = PatchKeyboard::assign_from(&module_parameters.keyboard);
        let mixer = PatchMixer::assign_from(&module_parameters.mixer);
        let filter = PatchFilter::assign_from(&module_parameters.filter);
        let oscillators = patch_oscillators_from_module_oscillators(&module_parameters.oscillators);
        let envelope = patch_envelopes_from_module_envelopes(&module_parameters.envelopes);
        let lfo = patch_lfos_from_module_lfos(&module_parameters.lfos);
        let mod_matrix = PatchModMatrix::assign_from(&module_parameters.mod_matrix);
        let effect = patch_effects_from_module_effects(&module_parameters.effects);

        Self {
            oscillator: oscillators,
            keyboard,
            mixer,
            filter,
            envelope,
            lfo,
            effect,
            mod_matrix,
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
    let mod_matrix = PatchModMatrix::assign_to(&patch.mod_matrix);
    let effects = patch_effects_to_module_effects(&patch.effect);

    ModuleParameters {
        filter,
        mixer,
        keyboard,
        lfos,
        envelopes,
        oscillators,
        effects,
        mod_matrix,
    }
}

fn patch_effects_from_module_effects(
    module_effects: &Vec<EffectParameters>,
) -> IndexMap<String, PatchEffect> {
    let mut effects = IndexMap::new();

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
    patch_effects: &IndexMap<String, PatchEffect>,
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
) -> IndexMap<String, PatchOscillator> {
    let mut oscillators = IndexMap::new();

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
    patch_oscillators: &IndexMap<String, PatchOscillator>,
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
        shape_parameter3: NormalizedValue::new(parameters.shape_parameter3),
        wave_shape_index: AtomicU8::new(parameters.wave_shape_index),
        gate_flag: AtomicBool::new(false),
        key_sync_enabled: AtomicBool::new(parameters.key_sync_enabled),
        hard_sync_enabled: AtomicBool::new(parameters.hard_sync_enabled),
        portamento_enabled: AtomicBool::new(parameters.portamento_enabled),
        portamento_time: PortamentoBuffers::new(parameters.portamento_time),
        clipper_boost: AtomicU8::new(parameters.clipper_boost),
        pitch_envelope_amount: BiPolarNormalizedValue::new(parameters.pitch_envelope_amount),
        vibrato_amount: BiPolarNormalizedValue::new(parameters.vibrato_amount),
    }
}

fn patch_envelopes_from_module_envelopes(
    module_envelopes: &[EnvelopeParameters; EnvelopeIndex::COUNT],
) -> IndexMap<String, PatchEnvelope> {
    let mut envelopes = IndexMap::new();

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
    patch_envelopes: &IndexMap<String, PatchEnvelope>,
) -> [EnvelopeParameters; EnvelopeIndex::COUNT] {
    let amp_parameters = patch_envelopes
        .get(&EnvelopeIndex::Amp.to_string())
        .copied()
        .unwrap_or_default();
    let filter_parameters = patch_envelopes
        .get(&EnvelopeIndex::Filter.to_string())
        .copied()
        .unwrap_or_default();
    let envelope1_parameters = patch_envelopes
        .get(&EnvelopeIndex::Envelope1.to_string())
        .copied()
        .unwrap_or_default();
    let envelope2_parameters = patch_envelopes
        .get(&EnvelopeIndex::Envelope2.to_string())
        .copied()
        .unwrap_or_default();

    let amp_envelope = create_envelope_parameters(EnvelopeIndex::Amp, amp_parameters);
    let filter_envelope = create_envelope_parameters(EnvelopeIndex::Filter, filter_parameters);
    let envelope1 = create_envelope_parameters(EnvelopeIndex::Envelope1, envelope1_parameters);
    let envelope2 = create_envelope_parameters(EnvelopeIndex::Envelope2, envelope2_parameters);

    [amp_envelope, filter_envelope, envelope1, envelope2]
}

fn create_envelope_parameters(
    envelope: EnvelopeIndex,
    parameters: PatchEnvelope,
) -> EnvelopeParameters {
    EnvelopeParameters {
        index: AtomicI32::new(envelope as i32),
        attack_ms: Milliseconds::new(
            parameters
                .attack_ms
                .clamp(MIN_ATTACK_MILLISECONDS, MAX_ATTACK_MILLISECONDS),
        ),
        decay_ms: Milliseconds::new(
            parameters
                .decay_ms
                .clamp(MIN_DECAY_MILLISECONDS, MAX_DECAY_MILLISECONDS),
        ),
        release_ms: Milliseconds::new(
            parameters
                .release_ms
                .clamp(MIN_RELEASE_MILLISECONDS, MAX_RELEASE_MILLISECONDS),
        ),
        sustain_level: NormalizedValue::new(parameters.sustain_level),
        amount: NormalizedValue::new(parameters.amount),
        sustain_pedal: AtomicBool::new(parameters.sustain_pedal),
        is_inverted: AtomicBool::new(parameters.is_inverted),
        legato_is_enabled: AtomicBool::new(parameters.legato_is_enabled),
        gate_flag: AtomicU8::default(),
    }
}

fn patch_lfos_from_module_lfos(
    module_lfos: &[LfoParameters; LfoIndex::COUNT],
) -> IndexMap<String, PatchLfo> {
    let mut lfos = IndexMap::new();

    for lfo in module_lfos {
        let Some(name) = LfoIndex::from_i32(lfo.index.load(Relaxed)) else {
            continue;
        };
        let parameters = PatchLfo::assign_from(lfo);
        lfos.insert(name.to_string(), parameters);
    }

    lfos
}

fn patch_lfos_to_module_lfos(
    patch_lfos: &IndexMap<String, PatchLfo>,
) -> [LfoParameters; LfoIndex::COUNT] {
    let vibrato_parameters = patch_lfos
        .get(&LfoIndex::Vibrato.to_string())
        .copied()
        .unwrap_or_default();
    let lfo1_parameters = patch_lfos
        .get(&LfoIndex::Lfo1.to_string())
        .copied()
        .unwrap_or_default();
    let lfo2_parameters = patch_lfos
        .get(&LfoIndex::Lfo2.to_string())
        .copied()
        .unwrap_or_default();

    let vibrato_lfo = create_lfo_parameters(LfoIndex::Vibrato, vibrato_parameters);
    let envelope1 = create_lfo_parameters(LfoIndex::Lfo1, lfo1_parameters);
    let envelope2 = create_lfo_parameters(LfoIndex::Lfo2, lfo2_parameters);

    [vibrato_lfo, envelope1, envelope2]
}

fn create_lfo_parameters(lfo: LfoIndex, parameters: PatchLfo) -> LfoParameters {
    LfoParameters {
        index: AtomicI32::new(lfo as i32),
        frequency: Hertz::new(parameters.frequency),
        synced_frequency: Hertz::new(Defaults::LFO_SYNCED_FREQUENCY),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::filter::FilterParameters;
    use crate::modules::lfo::LfoParameters;
    use crate::synthesizer::patches::parse_patch_str;
    use crate::synthesizer::{KeyboardParameters, MixerParameters};
    use accsyn_core::math::f32s_are_equal;
    use strum::EnumCount;

    fn assert_f32_eq(actual: f32, expected: f32, what: &str) {
        assert!(
            f32s_are_equal(actual, expected),
            "{what}: expected {expected}, got {actual:?}"
        );
    }

    // ---- table key <-> array position ------------------------------------------------

    #[test]
    fn oscillator_table_keys_map_to_array_positions() {
        let parameters = parse_patch_str(
            "[oscillator.sub]\nfine_tune = 11\n\
             [oscillator.one]\nfine_tune = 22\n\
             [oscillator.two]\nfine_tune = 33\n\
             [oscillator.three]\nfine_tune = 44\n",
        )
        .unwrap();

        let tunes: Vec<i8> = parameters
            .oscillators
            .iter()
            .map(|oscillator| oscillator.fine_tune.load())
            .collect();
        assert_eq!(
            tunes,
            [11, 22, 33, 44],
            "sub/one/two/three -> positions 0..4"
        );

        // Oscillator Index is a statically set enum value with a max of 4 it can't wrap i32
        #[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)]
        for (position, oscillator) in parameters.oscillators.iter().enumerate() {
            assert_eq!(oscillator.index.load(Relaxed), position as i32);
        }
    }

    #[test]
    fn envelope_and_lfo_table_keys_map_to_array_positions() {
        let parameters = parse_patch_str(
            "[envelope.amp]\nattack_ms = 101\n\
             [envelope.filter]\nattack_ms = 202\n\
             [envelope.envelope1]\nattack_ms = 303\n\
             [envelope.envelope2]\nattack_ms = 404\n\
             [lfo.vibrato]\nfrequency = 3.0\n\
             [lfo.lfo1]\nfrequency = 7.0\n\
             [lfo.lfo2]\nfrequency = 9.0\n",
        )
        .unwrap();

        let attacks: Vec<u32> = parameters
            .envelopes
            .iter()
            .map(|envelope| envelope.attack_ms.load())
            .collect();
        assert_eq!(
            attacks,
            [101, 202, 303, 404],
            "amp/filter/envelope1/envelope2 -> positions 0..4"
        );

        assert_f32_eq(
            parameters.lfos[0].frequency.load(),
            3.0,
            "lfo.vibrato -> lfos[0]",
        );
        assert_f32_eq(
            parameters.lfos[1].frequency.load(),
            7.0,
            "lfo.lfo1 -> lfos[1]",
        );
        assert_f32_eq(
            parameters.lfos[2].frequency.load(),
            9.0,
            "lfo.lfo2 -> lfos[2]",
        );

        // Envelope Index is a statically set enum it can't wrap i32
        #[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)]
        for (position, envelope) in parameters.envelopes.iter().enumerate() {
            assert_eq!(envelope.index.load(Relaxed), position as i32);
        }

        // LFo Index is a statically set enum it can't wrap i32
        #[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)]
        for (position, lfo) in parameters.lfos.iter().enumerate() {
            assert_eq!(lfo.index.load(Relaxed), position as i32);
        }
    }

    #[test]
    fn effect_table_keys_map_to_effect_index_positions() {
        // saturation is EffectIndex 0, delay is 12, reverb is 13, filter (utility) is 14.
        let parameters = parse_patch_str(
            "[effect.saturation]\nis_enabled = true\n\
             [effect.delay]\nis_enabled = true\n\
             [effect.filter]\nis_enabled = true\n",
        )
        .unwrap();

        assert_eq!(parameters.effects.len(), EffectIndex::COUNT);

        // Effect Index is a statically set enum it can't wrap i32
        #[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)]
        for (position, effect) in parameters.effects.iter().enumerate() {
            assert_eq!(effect.index.load(Relaxed), position as i32);
        }
        assert!(parameters.effects[0].is_enabled.load(Relaxed), "saturation");
        assert!(parameters.effects[12].is_enabled.load(Relaxed), "delay");
        assert!(
            parameters.effects[14].is_enabled.load(Relaxed),
            "utility filter"
        );
        assert!(
            !parameters.effects[1].is_enabled.load(Relaxed),
            "compressor absent from the patch -> disabled default"
        );
        assert!(
            !parameters.effects[13].is_enabled.load(Relaxed),
            "reverb absent from the patch -> disabled default"
        );
    }

    #[test]
    fn snapshot_from_module_parameters_emits_every_table_key() {
        let snapshot = PatchSnapShot::new(&parse_patch_str("").unwrap());

        let mut oscillators: Vec<&str> = snapshot.oscillator.keys().map(String::as_str).collect();
        oscillators.sort_unstable();
        assert_eq!(oscillators, ["one", "sub", "three", "two"]);

        let mut envelopes: Vec<&str> = snapshot.envelope.keys().map(String::as_str).collect();
        envelopes.sort_unstable();
        assert_eq!(envelopes, ["amp", "envelope1", "envelope2", "filter"]);

        let mut lfos: Vec<&str> = snapshot.lfo.keys().map(String::as_str).collect();
        lfos.sort_unstable();
        assert_eq!(lfos, ["lfo1", "lfo2", "vibrato"]);

        assert_eq!(
            snapshot.effect.len(),
            EffectIndex::COUNT,
            "every effect gets a table"
        );
    }

    // ---- round trips ----------------------------------------------------------------

    #[test]
    fn module_parameters_round_trip_through_snapshot_preserves_persisted_fields() {
        let source = parse_patch_str(
            "[filter]\ncutoff_frequency = 1234.5\nresonance = 0.42\nfilter_poles = 2\nkey_tracking_amount = 0.63\ncutoff_modulation_amount = 0.3\n\
             [keyboard]\nvelocity_curve = 0.7\npitch_bend_range = 5\npolarity_flipped = true\n\
             [mixer.output]\nlevel = 0.55\nbalance = -0.2\nsoft_clip_is_enabled = false\n\
             [mixer.oscillator.two]\nlevel = 0.33\nbalance = 0.1\nis_muted = true\n\
             [oscillator.two]\nfine_tune = 17\ncourse_tune = -4\nwave_shape_index = 5\nhard_sync_enabled = true\nclipper_boost = 6\nvibrato_amount = 0.4\n\
             [envelope.filter]\nattack_ms = 111\ndecay_ms = 222\nrelease_ms = 333\nsustain_level = 0.4\namount = 0.6\nis_inverted = true\n\
             [lfo.vibrato]\nfrequency = 6.5\nrange = 1.25\nphase = 0.3\nclock_synced = true\nthirty_second_notes = 16\n\
             [mod_matrix.routes]\nVibrato = \"VibratoLfo\"\nVibratoAmount = \"ModWheel\"\n\
             [effect.chorus]\nis_enabled = true\nparameters = [0.9, 0.1, 0.2, 0.3]\n",
        )
        .unwrap();

        let round_tripped = create_module_parameters(&PatchSnapShot::new(&source));

        assert_eq!(
            serde_json::to_value(&source).unwrap(),
            serde_json::to_value(&round_tripped).unwrap(),
            "every persisted field must survive ModuleParameters -> PatchSnapShot -> ModuleParameters"
        );
    }

    #[test]
    fn snapshot_survives_a_toml_text_round_trip() {
        let snapshot = PatchSnapShot::new(
            &parse_patch_str(
                "[oscillator.sub]\nfine_tune = 9\n[effect.phaser]\nis_enabled = true\n",
            )
            .unwrap(),
        );

        let text = toml::to_string_pretty(&snapshot).unwrap();
        let reparsed: PatchSnapShot = toml::from_str(&text).unwrap();

        assert_eq!(
            serde_json::to_value(&snapshot).unwrap(),
            serde_json::to_value(&reparsed).unwrap(),
        );
    }

    #[test]
    fn each_oscillator_shape_parameter_survives_a_snapshot_and_toml_round_trip() {
        // Distinct values per parameter and per oscillator, so a parameter saved from (or loaded
        // into) the wrong field cannot go unnoticed.
        let source = parse_patch_str(
            "[oscillator.sub]\nshape_parameter1 = 0.125\nshape_parameter2 = 0.25\nshape_parameter3 = 0.5\n\
             [oscillator.one]\nshape_parameter1 = 0.75\nshape_parameter2 = 0.375\nshape_parameter3 = 0.625\n\
             [oscillator.two]\nshape_parameter1 = 0.875\nshape_parameter2 = 0.0625\nshape_parameter3 = 0.1875\n\
             [oscillator.three]\nshape_parameter1 = 0.3125\nshape_parameter2 = 0.4375\nshape_parameter3 = 0.9375\n",
        )
        .unwrap();

        let snapshot = PatchSnapShot::new(&source);
        let text = toml::to_string_pretty(&snapshot).unwrap();
        let reparsed: PatchSnapShot = toml::from_str(&text).unwrap();
        let from_snapshot = create_module_parameters(&snapshot);
        let from_toml = create_module_parameters(&reparsed);

        for (name, loaded) in [("snapshot", &from_snapshot), ("toml text", &from_toml)] {
            for (position, expected) in source.oscillators.iter().enumerate() {
                let actual = &loaded.oscillators[position];
                assert_f32_eq(
                    actual.shape_parameter1.load(),
                    expected.shape_parameter1.load(),
                    &format!("{name} oscillator {position} shape_parameter1"),
                );
                assert_f32_eq(
                    actual.shape_parameter2.load(),
                    expected.shape_parameter2.load(),
                    &format!("{name} oscillator {position} shape_parameter2"),
                );
                assert_f32_eq(
                    actual.shape_parameter3.load(),
                    expected.shape_parameter3.load(),
                    &format!("{name} oscillator {position} shape_parameter3"),
                );
            }
        }
    }

    // ---- #[serde(default)] resilience ----------------------------------------------

    #[test]
    fn empty_patch_loads_musically_sensible_defaults_not_zeros() {
        let parameters = parse_patch_str("").unwrap();

        assert_f32_eq(
            parameters.filter.cutoff_frequency.load(),
            FilterParameters::default().cutoff_frequency.load(),
            "filter cutoff must default to the live default, not 0",
        );
        assert_eq!(
            parameters.filter.filter_poles.load(),
            FilterParameters::default().filter_poles.load(),
        );
        assert_f32_eq(
            parameters.mixer.level.load(),
            MixerParameters::default().level.load(),
            "mixer output level",
        );
        assert!(
            parameters.mixer.soft_clip_is_enabled.load(Relaxed),
            "soft clip defaults on",
        );
        for input in &parameters.mixer.quad_mixer_inputs {
            assert_f32_eq(
                input.level.load(),
                1.0,
                "mixer input level defaults to unity",
            );
        }
        assert_f32_eq(
            parameters.keyboard.velocity_curve.load(),
            KeyboardParameters::default().velocity_curve.load(),
            "velocity curve",
        );
        for lfo in &parameters.lfos {
            assert_f32_eq(
                lfo.range.load(),
                LfoParameters::default().range.load(),
                "lfo range must default to the live default, not 0",
            );
        }
    }

    #[test]
    fn missing_fields_fall_back_per_field_not_whole_table() {
        // The table is present but only names `resonance`; every other filter field must still
        // come from the default rather than collapsing to zero.
        let parameters = parse_patch_str("[filter]\nresonance = 0.5\n").unwrap();

        assert_f32_eq(
            parameters.filter.resonance.load(),
            0.5,
            "explicit field kept",
        );
        assert_f32_eq(
            parameters.filter.cutoff_frequency.load(),
            FilterParameters::default().cutoff_frequency.load(),
            "omitted field defaulted",
        );
    }

    #[test]
    fn unknown_fields_and_tables_are_ignored_for_forward_compat() {
        let parameters = parse_patch_str(
            "[filter]\ncutoff_frequency = 5000.0\nsome_future_field = 42\n\
             [a_table_from_the_future]\nx = 1\n",
        );

        assert!(parameters.is_ok(), "unknown keys must not fail the load");
        assert_f32_eq(
            parameters.unwrap().filter.cutoff_frequency.load(),
            5000.0,
            "known fields still parse alongside unknown ones",
        );
    }

    #[test]
    fn missing_effect_tables_fill_to_the_full_chain() {
        let parameters = parse_patch_str("[effect.saturation]\nis_enabled = true\n").unwrap();

        assert_eq!(parameters.effects.len(), EffectIndex::COUNT);
        assert!(parameters.effects[0].is_enabled.load(Relaxed));
        for effect in &parameters.effects[1..] {
            assert!(
                !effect.is_enabled.load(Relaxed),
                "filled slots are disabled"
            );
        }
    }

    // ---- clamping / live-state ------------------------------------------------------

    #[test]
    fn out_of_range_values_are_clamped_on_load() {
        let parameters = parse_patch_str(
            "[envelope.amp]\nattack_ms = 9999999\ndecay_ms = 1\nrelease_ms = 1\n\
             [filter]\ncutoff_frequency = 999999.0\n",
        )
        .unwrap();

        assert_eq!(
            parameters.envelopes[0].attack_ms.load(),
            MAX_ATTACK_MILLISECONDS
        );
        assert_eq!(
            parameters.envelopes[0].decay_ms.load(),
            MIN_DECAY_MILLISECONDS
        );
        assert_eq!(
            parameters.envelopes[0].release_ms.load(),
            MIN_RELEASE_MILLISECONDS
        );

        // `create_module_parameters` sanitizes through the field new type only: `Hertz::new`
        // clamps to `MAX_HERTZ_VALUE` (20 kHz), NOT the filter's own `MAX_FILTER_CUTOFF`
        // (16.8 kHz) — that tighter clamp is applied later by `FilterParameters::assign_from`
        // on the preset-apply path. Either way the raw 999999.0 never survives.
        let cutoff = parameters.filter.cutoff_frequency.load();
        assert!(
            cutoff.is_finite() && cutoff <= Defaults::MAX_HERTZ_VALUE,
            "cutoff sanitized through Hertz::new, got {cutoff}",
        );
    }
}
