use crate::ui::constants::{
    DEFAULT_FINE_TUNE_NORMAL_VALUE, EFFECTS_MIDI_CHANNEL_LIST, MIDI_CHANNEL_LIST,
};
use accsyn_core::defaults::Defaults;
use accsyn_core::math::{
    EXPONENTIAL_ENVELOPE_CURVE_ATTACK_VALUES, EXPONENTIAL_ENVELOPE_CURVE_DECAY_VALUES,
    EXPONENTIAL_ENVELOPE_CURVE_RELEASE_VALUES, EXPONENTIAL_PORTAMENTO_COEFFICIENT,
    normal_value_from_exponential_curve_and_coefficient,
    normal_value_from_exponential_curve_envelope_time, normal_value_from_exponential_level_curve,
    normalize_float_range, normalize_lfo_center_value, normalize_lfo_range_value,
    normalize_signed_integer_range, normalize_unsigned_integer_range,
};
use accsyn_core::synth_events::LfoSyncInterval;
use accsyn_engine::modules::envelope::{
    DEFAULT_ENVELOPE_MILLISECONDS, DEFAULT_ENVELOPE_SUSTAIN_LEVEL, DEFAULT_IS_INVERTED,
    DEFAULT_LEGATO_IS_ENABLED, EnvelopeParameters, MAX_ATTACK_MILLISECONDS, MAX_DECAY_MILLISECONDS,
    MAX_RELEASE_MILLISECONDS, MIN_ATTACK_MILLISECONDS, MIN_DECAY_MILLISECONDS,
    MIN_RELEASE_MILLISECONDS,
};
use accsyn_engine::modules::filter::FilterParameters;
use accsyn_engine::modules::lfo::LfoParameters;
use accsyn_engine::modules::mod_matrix::{Destination, ModMatrixParameters};
use accsyn_engine::modules::oscillator::constants::{
    DEFAULT_HARD_SYNC_ENABLED, DEFAULT_KEY_SYNC_ENABLED, DEFAULT_POLARITY_FLIPPED,
    DEFAULT_SUSTAIN_PEDAL_FLIPPED, MAX_CLIP_BOOST, MIN_CLIP_BOOST,
};
use accsyn_engine::modules::oscillator::{OscillatorParameters, WaveShape};
use accsyn_engine::synthesizer::clock::ClockParameters;
use accsyn_engine::synthesizer::midi_value_converters::{
    normal_value_from_exponential_lfo_frequency, normal_value_from_velocity_curve,
};
use accsyn_engine::synthesizer::{KeyboardParameters, MixerParameters};

use std::sync::atomic::Ordering::Relaxed;

#[derive(Clone, Debug)]
pub struct UIAudioDevice {
    pub output_device_index: i32,
    pub left_channel_index: i32,
    pub right_channel_index: i32,
    pub sample_rate_index: i32,
    pub buffer_size_index: i32,
    pub output_devices: Vec<String>,
    pub left_channels: Vec<String>,
    pub right_channels: Vec<String>,
    pub sample_rates: Vec<String>,
    pub buffer_sizes: Vec<String>,
}

impl Default for UIAudioDevice {
    fn default() -> Self {
        let sample_rates = Defaults::SUPPORTED_SAMPLE_RATES
            .iter()
            .map(ToString::to_string)
            .collect();
        let buffer_sizes = Defaults::SUPPORTED_BUFFER_SIZES
            .iter()
            .map(ToString::to_string)
            .collect();
        Self {
            output_device_index: Defaults::AUDIO_DEVICE_INDEX,
            left_channel_index: Defaults::LEFT_CHANNEL_INDEX,
            right_channel_index: Defaults::LEFT_CHANNEL_INDEX,
            sample_rate_index: i32::try_from(Defaults::SAMPLE_RATE_INDEX).unwrap_or(0),
            buffer_size_index: i32::try_from(Defaults::BUFFER_SIZE_INDEX).unwrap_or(0),
            output_devices: Vec::new(),
            left_channels: Vec::new(),
            right_channels: Vec::new(),
            sample_rates,
            buffer_sizes,
        }
    }
}

#[derive(Clone, Debug)]
pub struct UIMidiPort {
    pub input_ports: Vec<String>,
    pub input_port_index: i32,
    pub channels: Vec<String>,
    pub effects_channels: Vec<String>,
    pub input_channel_index: i32,
    pub effects_channel_index: i32,
}

impl Default for UIMidiPort {
    fn default() -> Self {
        Self {
            channels: MIDI_CHANNEL_LIST.iter().map(ToString::to_string).collect(),
            effects_channels: EFFECTS_MIDI_CHANNEL_LIST
                .iter()
                .map(ToString::to_string)
                .collect(),
            input_ports: Vec::new(),
            input_port_index: i32::default(),
            input_channel_index: i32::default(),
            effects_channel_index: i32::default(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct UIOscillator {
    pub wave_shape_index: i32,
    pub fine_tune: f32,
    pub course_tune: i32,
    pub clipper_boost: f32,
    pub parameter1: f32,
    pub parameter2: f32,
    pub parameter3: f32,
    pub pitch_envelope_amount: f32,
}

impl Default for UIOscillator {
    fn default() -> Self {
        Self {
            wave_shape_index: 0,
            fine_tune: DEFAULT_FINE_TUNE_NORMAL_VALUE,
            course_tune: 0,
            clipper_boost: 0.0,
            parameter1: 0.0,
            parameter2: 0.0,
            parameter3: 0.0,
            pitch_envelope_amount: 0.0,
        }
    }
}

impl UIOscillator {
    pub fn from_synth_parameters(parameters: &OscillatorParameters) -> Self {
        Self {
            wave_shape_index: i32::from(parameters.wave_shape_index.load(Relaxed)),
            fine_tune: normalize_signed_integer_range(
                i32::from(parameters.fine_tune.load()),
                i32::from(Defaults::OSCILLATOR_FINE_TUNE_MIN_CENTS),
                i32::from(Defaults::OSCILLATOR_FINE_TUNE_MAX_CENTS),
            ),
            course_tune: i32::from(parameters.course_tune.load()),
            clipper_boost: normalize_unsigned_integer_range(
                u32::from(parameters.clipper_boost.load(Relaxed)),
                u32::from(MIN_CLIP_BOOST),
                u32::from(MAX_CLIP_BOOST),
            ),
            parameter1: parameters.shape_parameter1.load(),
            parameter2: parameters.shape_parameter2.load(),
            parameter3: parameters.shape_parameter3.load(),
            pitch_envelope_amount: normalize_float_range(
                parameters.pitch_envelope_amount.load(),
                Defaults::OSCILLATOR_MIN_PITCH_ENVELOPE_AMOUNT,
                Defaults::OSCILLATOR_MAX_PITCH_ENVELOPE_AMOUNT,
            ),
        }
    }
}

#[derive(Clone, Default, Debug, Copy)]
pub struct UIFilterCutoff {
    pub cutoff: f32,
    pub resonance: f32,
}

impl UIFilterCutoff {
    pub fn from_synth_parameters(parameters: &FilterParameters) -> Self {
        let cutoff = parameters.cutoff_frequency.load();
        Self {
            cutoff,
            resonance: normalize_float_range(
                parameters.resonance.load(),
                Defaults::MIN_FILTER_RESONANCE,
                Defaults::MAX_FILTER_RESONANCE,
            ),
        }
    }
}

#[derive(Clone, Default, Debug, Copy)]
pub struct UIFilterOptions {
    pub poles: i32,
    pub key_track: f32,
    pub envelope_amount: f32,
    pub cutoff_modulation_amount: f32,
    pub resonance_modulation_amount: f32,
}

impl UIFilterOptions {
    pub fn from_synth_parameters(
        parameters: &FilterParameters,
        envelope: &EnvelopeParameters,
    ) -> Self {
        Self {
            poles: i32::from(parameters.filter_poles.load()),
            key_track: parameters.key_tracking_amount.load(),
            envelope_amount: envelope.amount.load(),
            cutoff_modulation_amount: parameters.cutoff_modulation_amount.load(),
            resonance_modulation_amount: parameters.cutoff_modulation_amount.load(),
        }
    }
}

#[derive(Clone, Default, Debug, Copy)]
pub(crate) struct UIClockOptions {
    pub(crate) midi_bpm: i32,
    pub(crate) internal_bpm: i32,
}

impl UIClockOptions {
    pub fn from_clock_parameters(parameters: &ClockParameters) -> Self {
        Self {
            midi_bpm: i32::from(parameters.midi_bpm.load(Relaxed)),
            internal_bpm: i32::from(parameters.internal_bpm.load(Relaxed)),
        }
    }
}

#[derive(Debug, Clone)]
pub struct UILfo {
    pub frequency: f32,
    pub thirty_second_notes: String,
    pub clock_synced: bool,
    pub key_synced: bool,
    pub phase: f32,
    pub wave_shape_index: i32,
    pub center_value: f32,
    pub range: f32,
}

impl Default for UILfo {
    fn default() -> Self {
        Self {
            frequency: Defaults::LFO_FREQUENCY,
            thirty_second_notes: LfoSyncInterval::default().display(),
            clock_synced: Defaults::CLOCK_SYNCED_STATE,
            key_synced: Defaults::KEY_SYNCED_STATE,
            phase: Defaults::LFO_PHASE,
            wave_shape_index: WaveShape::default() as i32,
            center_value: Defaults::LFO_CENTER_VALUE_NORMALIZED,
            range: Defaults::LFO_MAX_RANGE_NORMALIZED,
        }
    }
}

impl UILfo {
    pub fn from_synth_parameters(parameters: &LfoParameters) -> Self {
        Self {
            frequency: normal_value_from_exponential_lfo_frequency(parameters.frequency.load()),
            thirty_second_notes: LfoSyncInterval::from_thirty_second_notes(
                parameters.thirty_second_notes.load(Relaxed),
            )
            .unwrap_or_default()
            .display(),
            clock_synced: parameters.clock_synced.load(Relaxed),
            key_synced: parameters.key_synced.load(Relaxed),
            phase: parameters.phase.load(),
            wave_shape_index: i32::from(parameters.wave_shape.load(Relaxed)),
            center_value: normalize_lfo_center_value(parameters.center_value.load()),
            range: normalize_lfo_range_value(parameters.range.load()),
        }
    }
}

#[derive(Clone, Debug, Copy)]
pub struct UIEnvelope {
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
    pub inverted: bool,
    pub legato: bool,
}

impl Default for UIEnvelope {
    fn default() -> Self {
        let attack = normal_value_from_exponential_curve_envelope_time(
            DEFAULT_ENVELOPE_MILLISECONDS,
            EXPONENTIAL_ENVELOPE_CURVE_ATTACK_VALUES,
            MIN_ATTACK_MILLISECONDS,
            MAX_ATTACK_MILLISECONDS,
        );
        let decay = normal_value_from_exponential_curve_envelope_time(
            DEFAULT_ENVELOPE_MILLISECONDS,
            EXPONENTIAL_ENVELOPE_CURVE_DECAY_VALUES,
            MIN_DECAY_MILLISECONDS,
            MAX_DECAY_MILLISECONDS,
        );
        let release = normal_value_from_exponential_curve_envelope_time(
            DEFAULT_ENVELOPE_MILLISECONDS,
            EXPONENTIAL_ENVELOPE_CURVE_RELEASE_VALUES,
            MIN_RELEASE_MILLISECONDS,
            MAX_RELEASE_MILLISECONDS,
        );

        Self {
            attack,
            decay,
            sustain: DEFAULT_ENVELOPE_SUSTAIN_LEVEL,
            release,
            inverted: DEFAULT_IS_INVERTED,
            legato: DEFAULT_LEGATO_IS_ENABLED,
        }
    }
}

impl UIEnvelope {
    pub fn from_synth_parameters(parameters: &EnvelopeParameters) -> Self {
        Self {
            attack: normal_value_from_exponential_curve_envelope_time(
                parameters.attack_ms.load(),
                EXPONENTIAL_ENVELOPE_CURVE_ATTACK_VALUES,
                MIN_ATTACK_MILLISECONDS,
                MAX_ATTACK_MILLISECONDS,
            ),
            decay: normal_value_from_exponential_curve_envelope_time(
                parameters.decay_ms.load(),
                EXPONENTIAL_ENVELOPE_CURVE_DECAY_VALUES,
                MIN_DECAY_MILLISECONDS,
                MAX_DECAY_MILLISECONDS,
            ),
            sustain: parameters.sustain_level.load(),
            release: normal_value_from_exponential_curve_envelope_time(
                parameters.release_ms.load(),
                EXPONENTIAL_ENVELOPE_CURVE_RELEASE_VALUES,
                MIN_RELEASE_MILLISECONDS,
                MAX_RELEASE_MILLISECONDS,
            ),
            inverted: parameters.is_inverted.load(Relaxed),
            legato: parameters.legato_is_enabled.load(Relaxed),
        }
    }
}

#[derive(Clone, Debug)]
pub struct UIMixer {
    pub level: f32,
    pub balance: f32,
    pub is_muted: bool,
}
impl UIMixer {
    pub fn from_synth_parameters(parameters: &MixerParameters) -> Self {
        Self {
            level: normal_value_from_exponential_level_curve(parameters.level.load()),
            balance: normalize_float_range(
                parameters.balance.load(),
                Defaults::MIN_BALANCE_RANGE,
                Defaults::MAX_BALANCE_RANGE,
            ),
            is_muted: parameters.is_muted.load(Relaxed),
        }
    }
}

// The bools are named and their purpose is clear in this struct so no confusion is introduced.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Copy)]
pub struct UIGlobalOptions {
    pub portamento_time: f32,
    pub portamento_is_enabled: bool,
    pub pitch_bend_range: i32,
    pub velocity_curve_slope: f32,
    pub hard_sync_is_enabled: bool,
    pub key_sync_is_enabled: bool,
    pub polarity_is_flipped: bool,
    pub soft_clip_is_enabled: bool,
    pub sustain_is_enabled: bool,
}

impl UIGlobalOptions {
    pub fn from_synth_parameters(
        keyboard_parameters: &KeyboardParameters,
        oscillator_parameters: &OscillatorParameters,
        envelope_parameters: &EnvelopeParameters,
        mixer_parameters: &MixerParameters,
    ) -> Self {
        Self {
            portamento_time: normal_value_from_exponential_curve_and_coefficient(
                f32::from(oscillator_parameters.portamento_time.load()),
                EXPONENTIAL_PORTAMENTO_COEFFICIENT,
            ),
            portamento_is_enabled: oscillator_parameters.portamento_enabled.load(Relaxed),
            pitch_bend_range: i32::from(keyboard_parameters.pitch_bend_range.load(Relaxed)),
            velocity_curve_slope: normal_value_from_velocity_curve(
                keyboard_parameters.velocity_curve.load(),
            ),
            hard_sync_is_enabled: oscillator_parameters.hard_sync_enabled.load(Relaxed),
            key_sync_is_enabled: oscillator_parameters.key_sync_enabled.load(Relaxed),
            polarity_is_flipped: keyboard_parameters.polarity_flipped.load(Relaxed),
            soft_clip_is_enabled: mixer_parameters.soft_clip_is_enabled.load(Relaxed),
            sustain_is_enabled: envelope_parameters.sustain_pedal.load(Relaxed),
        }
    }
}
impl Default for UIGlobalOptions {
    fn default() -> Self {
        Self {
            portamento_time: Defaults::PORTAMENTO_TIME_NORMAL_VALUE,
            portamento_is_enabled: false,
            pitch_bend_range: i32::from(Defaults::PITCH_BEND_RANGE),
            velocity_curve_slope: Defaults::VELOCITY_CURVE_NORMAL_VALUE,
            hard_sync_is_enabled: DEFAULT_HARD_SYNC_ENABLED,
            key_sync_is_enabled: DEFAULT_KEY_SYNC_ENABLED,
            polarity_is_flipped: DEFAULT_POLARITY_FLIPPED,
            soft_clip_is_enabled: Defaults::OUTPUT_SOFT_CLIP_ENABLED,
            sustain_is_enabled: DEFAULT_SUSTAIN_PEDAL_FLIPPED,
        }
    }
}

#[derive(Default, Debug, Clone, Copy)]
pub struct UIModMatrix {
    pub vibrato_amount_source_index: i32,
    pub filter_cutoff_source_index: i32,
    pub osc_pitch_mod_source_index: i32,
    pub osc_clipper_boost_source_index: i32,
    pub osc_shape_specific_source_index: i32,
    pub sample_and_hold_input_source_index: i32,
    pub sample_and_hold_clock_source_index: i32,
    pub sample_and_hold_speed: f32,
    pub oscillator_sub_index: i32,
    pub oscillator_one_index: i32,
    pub oscillator_two_index: i32,
    pub oscillator_three_index: i32,
    pub portamento_time_index: i32,
    pub filter_resonance_source_index: i32,
}

impl UIModMatrix {
    pub fn from_synth_parameters(parameters: &ModMatrixParameters) -> Self {
        Self {
            vibrato_amount_source_index: parameters
                .source_from_destination(Destination::VibratoAmount)
                .load(Relaxed),
            filter_cutoff_source_index: parameters
                .source_from_destination(Destination::FilterCutoff)
                .load(Relaxed),
            osc_pitch_mod_source_index: parameters
                .source_from_destination(Destination::OscPitchEG)
                .load(Relaxed),
            osc_clipper_boost_source_index: parameters
                .source_from_destination(Destination::OscClipperBoost)
                .load(Relaxed),
            osc_shape_specific_source_index: parameters
                .source_from_destination(Destination::OscShapeSpecific)
                .load(Relaxed),
            sample_and_hold_input_source_index: parameters
                .source_from_destination(Destination::SampleAndHoldInput)
                .load(Relaxed),
            sample_and_hold_clock_source_index: parameters
                .source_from_destination(Destination::SampleAndHoldClock)
                .load(Relaxed),
            sample_and_hold_speed: parameters.sandh_speed.load(),
            oscillator_sub_index: parameters
                .source_from_destination(Destination::QuadMixerInputSub)
                .load(Relaxed),
            oscillator_one_index: parameters
                .source_from_destination(Destination::QuadMixerInputOne)
                .load(Relaxed),
            oscillator_two_index: parameters
                .source_from_destination(Destination::QuadMixerInputTwo)
                .load(Relaxed),
            oscillator_three_index: parameters
                .source_from_destination(Destination::QuadMixerInputThree)
                .load(Relaxed),
            portamento_time_index: parameters
                .source_from_destination(Destination::PortamentoTime)
                .load(Relaxed),
            filter_resonance_source_index: parameters
                .source_from_destination(Destination::FilterResonance)
                .load(Relaxed),
        }
    }
}

#[derive(Debug, Clone)]
pub struct UIEffect {
    pub is_enabled: bool,
    pub parameters: Vec<f32>,
}

impl Default for UIEffect {
    fn default() -> Self {
        Self {
            is_enabled: false,
            parameters: Defaults::EFFECT_PARAMETERS.to_vec(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use accsyn_core::math::f32s_are_equal;

    #[test]
    fn ui_lfo_from_default_synth_parameters_normalizes_center_value_and_range() {
        let parameters = LfoParameters::default();

        let result = UILfo::from_synth_parameters(&parameters);

        let expected_center = 0.5;
        let expected_range = 1.0;
        assert!(
            f32s_are_equal(result.center_value, expected_center),
            "Expected: {expected_center}, got: {:?}",
            result.center_value
        );
        assert!(
            f32s_are_equal(result.range, expected_range),
            "Expected: {expected_range}, got: {:?}",
            result.range
        );
    }

    #[test]
    fn ui_lfo_from_synth_parameters_normalizes_the_edges_of_the_engine_ranges() {
        let cases = [
            (Defaults::MIN_LFO_CENTER_VALUE, 0.0, 0.0, 0.0),
            (
                Defaults::MAX_LFO_CENTER_VALUE,
                Defaults::LFO_MAX_RANGE,
                1.0,
                1.0,
            ),
        ];

        for (engine_center, engine_range, expected_center, expected_range) in cases {
            let parameters = LfoParameters::default();
            parameters.center_value.store(engine_center);
            parameters.range.store(engine_range);

            let result = UILfo::from_synth_parameters(&parameters);

            assert!(
                f32s_are_equal(result.center_value, expected_center),
                "Engine center {engine_center}: Expected: {expected_center}, got: {:?}",
                result.center_value
            );
            assert!(
                f32s_are_equal(result.range, expected_range),
                "Engine range {engine_range}: Expected: {expected_range}, got: {:?}",
                result.range
            );
        }
    }

    #[test]
    fn ui_lfo_default_matches_values_derived_from_default_synth_parameters() {
        let default_ui_lfo = UILfo::default();
        let from_parameters = UILfo::from_synth_parameters(&LfoParameters::default());

        assert!(
            f32s_are_equal(default_ui_lfo.center_value, from_parameters.center_value),
            "Expected: {}, got: {:?}",
            from_parameters.center_value,
            default_ui_lfo.center_value
        );
        assert!(
            f32s_are_equal(default_ui_lfo.range, from_parameters.range),
            "Expected: {}, got: {:?}",
            from_parameters.range,
            default_ui_lfo.range
        );
    }
}
