use crate::modules::effects::{EffectParameters, PARAMETERS_PER_EFFECT};
use crate::modules::envelope::{
    DEFAULT_ENVELOPE_AMOUNT, DEFAULT_ENVELOPE_MILLISECONDS, DEFAULT_ENVELOPE_SUSTAIN_LEVEL,
    DEFAULT_IS_INVERTED, DEFAULT_LEGATO_IS_ENABLED, DEFAULT_SUSTAIN_PEDAL, EnvelopeParameters,
};
use crate::modules::filter::FilterParameters;
use crate::modules::lfo::LfoParameters;
use crate::modules::mod_matrix::{Destination, ModMatrixParameters, Route, Source};
use crate::modules::oscillator::constants::{
    DEFAULT_HARD_SYNC_ENABLED, DEFAULT_KEY_SYNC_ENABLED, DEFAULT_PORTAMENTO_ENABLED,
    DEFAULT_PORTAMENTO_TIME_IN_BUFFERS,
};
use crate::modules::oscillator::{OscillatorParameters, WaveShape};
use crate::synthesizer::{KeyboardParameters, MixerParameters, QuadMixerInput};
use accsyn_core::defaults::Defaults;
use accsyn_core::parameter_types::{Balance, FilterPoles, Hertz, NormalizedValue, VelocityCurve};
use accsyn_core::synth_events::OscillatorIndex;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8};
use strum::IntoEnumIterator;

#[derive(Debug, Copy, Clone, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct PatchOscillator {
    pub(crate) fine_tune: i8,
    pub(crate) course_tune: i8,
    pub(crate) pitch_bend: i16,
    pub(crate) shape_parameter1: f32,
    pub(crate) shape_parameter2: f32,
    pub(crate) shape_parameter3: f32,
    pub(crate) wave_shape_index: u8,
    pub(crate) key_sync_enabled: bool,
    pub(crate) hard_sync_enabled: bool,
    pub(crate) portamento_enabled: bool,
    pub(crate) portamento_time: u16,
    pub(crate) clipper_boost: u8,
    pub(crate) pitch_envelope_amount: f32,
    pub(crate) vibrato_amount: f32,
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
            shape_parameter3: oscillator.shape_parameter3.load(),
            wave_shape_index: oscillator.wave_shape_index.load(Relaxed),
            key_sync_enabled: oscillator.key_sync_enabled.load(Relaxed),
            hard_sync_enabled: oscillator.hard_sync_enabled.load(Relaxed),
            portamento_enabled: oscillator.portamento_enabled.load(Relaxed),
            portamento_time: oscillator.portamento_time.load(),
            clipper_boost: oscillator.clipper_boost.load(Relaxed),
            pitch_envelope_amount: oscillator.pitch_envelope_amount.load(),
            vibrato_amount: oscillator.vibrato_amount.load(),
        }
    }
}

impl Default for PatchOscillator {
    fn default() -> Self {
        Self {
            fine_tune: 0,
            course_tune: 0,
            pitch_bend: 0,
            shape_parameter1: 0.0,
            shape_parameter2: 0.0,
            shape_parameter3: 0.0,
            wave_shape_index: WaveShape::default() as u8,
            key_sync_enabled: DEFAULT_KEY_SYNC_ENABLED,
            hard_sync_enabled: DEFAULT_HARD_SYNC_ENABLED,
            portamento_enabled: DEFAULT_PORTAMENTO_ENABLED,
            portamento_time: DEFAULT_PORTAMENTO_TIME_IN_BUFFERS,
            clipper_boost: 0,
            pitch_envelope_amount: 0.0,
            vibrato_amount: 0.0,
        }
    }
}

#[derive(Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct PatchModMatrix {
    routes: IndexMap<Destination, Source>,
    sandh_speed: f32,
}

impl PatchModMatrix {
    pub(crate) fn assign_from(mod_matrix: &ModMatrixParameters) -> Self {
        log::debug!(target: "patch::format", "PatchModMatrix assign_from(ModuleParameters)");

        let mut routes = IndexMap::new();
        for route in &mod_matrix.routes {
            let Some(destination) = Destination::from_repr(route.destination.load(Relaxed)) else {
                continue;
            };

            let source = Source::from_repr(route.source.load(Relaxed)).unwrap_or_default();

            routes.insert(destination, source);
        }

        Self {
            routes,
            sandh_speed: mod_matrix.sandh_speed.load(),
        }
    }

    pub(crate) fn assign_to(&self) -> ModMatrixParameters {
        log::debug!(target: "patch::format", "PatchModMatrix assign_to(ModMatrixParameters)");

        let mut routes = vec![];
        for destination in Destination::iter() {
            let source = self.routes.get(&destination).copied().unwrap_or_default();

            let route = Route {
                destination: AtomicI32::new(destination as i32),
                source: AtomicI32::new(source as i32),
            };

            routes.push(route);
        }

        ModMatrixParameters {
            routes,
            sandh_speed: NormalizedValue::new(self.sandh_speed),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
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

impl Default for PatchKeyboard {
    fn default() -> Self {
        Self {
            mod_wheel_amount: 0.0,
            aftertouch_amount: 0.0,
            velocity_curve: Defaults::LINEAR_VELOCITY_CURVE_EXPONENT,
            polarity_flipped: false,
            pitch_bend_range: Defaults::PITCH_BEND_RANGE,
        }
    }
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize)]
#[serde(default)]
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

impl Default for PatchMixerInput {
    fn default() -> Self {
        Self {
            level: Defaults::QUAD_MIXER_LEVEL,
            balance: Defaults::QUAD_MIXER_BALANCE,
            is_muted: Defaults::QUAD_MIXER_IS_MUTED,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct PatchMixerOutput {
    level: f32,
    balance: f32,
    is_muted: bool,
    soft_clip_is_enabled: bool,
}

impl Default for PatchMixerOutput {
    fn default() -> Self {
        Self {
            level: Defaults::OUTPUT_MIXER_LEVEL,
            balance: Defaults::OUTPUT_MIXER_BALANCE,
            is_muted: Defaults::OUTPUT_MIXER_IS_MUTED,
            soft_clip_is_enabled: Defaults::OUTPUT_SOFT_CLIP_ENABLED,
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct PatchMixer {
    output: PatchMixerOutput,
    oscillator: IndexMap<String, PatchMixerInput>,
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

        let mut oscillator = IndexMap::new();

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
#[serde(default)]
pub(crate) struct PatchFilter {
    cutoff_frequency: f32,
    resonance: f32,
    filter_poles: u8,
    key_tracking_amount: f32,
    cutoff_modulation_amount: f32,
    resonance_modulation_amount: f32,
}

impl PatchFilter {
    pub(crate) fn assign_from(filter: &FilterParameters) -> Self {
        log::debug!(target: "patch::format", "PatchFilter assign_from(FilterParameters)");
        Self {
            cutoff_frequency: filter.cutoff_frequency.load(),
            resonance: filter.resonance.load(),
            filter_poles: filter.filter_poles.load(),
            key_tracking_amount: filter.key_tracking_amount.load(),
            cutoff_modulation_amount: filter.cutoff_modulation_amount.load(),
            resonance_modulation_amount: filter.resonance_modulation_amount.load(),
        }
    }

    pub(crate) fn assign_to(&self) -> FilterParameters {
        log::debug!(target: "patch::format", "PatchFilter assign_to(FilterParameters)");
        FilterParameters {
            cutoff_frequency: Hertz::new(self.cutoff_frequency),
            resonance: NormalizedValue::new(self.resonance),
            filter_poles: FilterPoles::new(self.filter_poles),
            key_tracking_amount: NormalizedValue::new(self.key_tracking_amount),
            cutoff_modulation_amount: NormalizedValue::new(self.cutoff_modulation_amount),
            resonance_modulation_amount: NormalizedValue::new(self.resonance_modulation_amount),
            current_note_number: AtomicU8::default(),
        }
    }
}

impl Default for PatchFilter {
    fn default() -> Self {
        Self {
            cutoff_frequency: Defaults::FILTER_FREQUENCY,
            resonance: 0.0,
            filter_poles: Defaults::FILTER_POLES,
            key_tracking_amount: Defaults::KEY_TRACKING_AMOUNT,
            cutoff_modulation_amount: 0.0,
            resonance_modulation_amount: 0.0,
        }
    }
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct PatchEnvelope {
    pub(crate) attack_ms: u32,
    pub(crate) decay_ms: u32,
    pub(crate) release_ms: u32,
    pub(crate) sustain_level: f32,
    pub(crate) amount: f32,
    pub(crate) sustain_pedal: bool,
    pub(crate) is_inverted: bool,
    pub(crate) legato_is_enabled: bool,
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
            legato_is_enabled: envelopes.legato_is_enabled.load(Relaxed),
        }
    }
}

impl Default for PatchEnvelope {
    fn default() -> Self {
        Self {
            attack_ms: DEFAULT_ENVELOPE_MILLISECONDS,
            decay_ms: DEFAULT_ENVELOPE_MILLISECONDS,
            sustain_level: DEFAULT_ENVELOPE_SUSTAIN_LEVEL,
            release_ms: DEFAULT_ENVELOPE_MILLISECONDS,
            amount: DEFAULT_ENVELOPE_AMOUNT,
            is_inverted: DEFAULT_IS_INVERTED,
            sustain_pedal: DEFAULT_SUSTAIN_PEDAL,
            legato_is_enabled: DEFAULT_LEGATO_IS_ENABLED,
        }
    }
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct PatchLfo {
    pub(crate) frequency: f32,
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

impl Default for PatchLfo {
    fn default() -> Self {
        Self {
            frequency: Defaults::LFO_FREQUENCY,
            thirty_second_notes: Defaults::LFO_THIRTY_SECOND_NOTES,
            clock_synced: Defaults::CLOCK_SYNCED_STATE,
            key_synced: Defaults::KEY_SYNCED_STATE,
            center_value: Defaults::LFO_CENTER_VALUE,
            range: Defaults::LFO_MAX_RANGE,
            phase: Defaults::LFO_PHASE,
            wave_shape: WaveShape::default() as u8,
        }
    }
}

#[derive(Debug, Copy, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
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
