use crate::synthesizer::midi_value_converters::midi_value_to_bool;
use crate::synthesizer::set_parameters::{
    set_effect_is_enabled, set_effect_parameter, set_envelope_amount, set_envelope_attack_time,
    set_envelope_decay_time, set_envelope_release_time, set_envelope_sustain_level,
    set_envelope_sustain_pedal, set_filter_cutoff, set_filter_poles, set_filter_resonance,
    set_key_tracking_amount, set_lfo_center_value, set_lfo_clock_sync, set_lfo_frequency,
    set_lfo_key_sync, set_lfo_phase, set_lfo_phase_reset, set_lfo_range, set_lfo_wave_shape,
    set_mod_wheel, set_oscillator_balance, set_oscillator_clip_boost, set_oscillator_hard_sync,
    set_oscillator_key_sync, set_oscillator_level, set_oscillator_mute, set_output_balance,
    set_output_level, set_output_mute, set_pitch_bend_range, set_portamento_enabled,
    set_portamento_time, set_velocity_curve,
};
use crate::synthesizer::{ModuleParameters, midi_messages};
use accsyn_core::defaults::Defaults;
use accsyn_core::effects::EffectIndex;
use accsyn_core::math::normalize_midi_value;
use accsyn_core::midi_events::{CC, FxCC};
use accsyn_core::synth_events::{EnvelopeIndex, LfoIndex, OscillatorIndex};
use accsyn_core::ui_events::UIUpdates;
use crossbeam_channel::Sender;
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;

// This function has to match every CC value, so it is going to be very long.
#[allow(clippy::too_many_lines)]
pub fn process_midi_input_cc_values(
    cc_value: CC,
    module_parameters: &Arc<ModuleParameters>,
    ui_update_sender: &Sender<UIUpdates>,
) {
    log::trace!(target: "synthesizer::midi", "CC received: {cc_value:?}");
    match cc_value {
        CC::ModWheel(value) => {
            set_mod_wheel(&module_parameters.keyboard, normalize_midi_value(value));
        }
        CC::VelocityCurve(value) => {
            let normal_value = normalize_midi_value(value);
            set_velocity_curve(&module_parameters.keyboard, normalize_midi_value(value));

            midi_messages::send_ui_update(ui_update_sender, UIUpdates::VelocityCurve(normal_value));
        }
        CC::PitchBendRange(value) => {
            let normal_value = normalize_midi_value(value);
            set_pitch_bend_range(&module_parameters.keyboard, normal_value);

            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::PitchBendRange(normal_value),
            );
        }
        CC::Volume(value) => {
            let normal_value = normalize_midi_value(value);
            set_output_level(&module_parameters.mixer, normal_value);
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::OutputMixerLevel(normal_value),
            );
        }
        CC::Balance(value) => {
            let normal_value = normalize_midi_value(value);
            set_output_balance(&module_parameters.mixer, normal_value);
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::OutputMixerBalance(normal_value),
            );
        }
        CC::Mute(value) => {
            let normal_value = normalize_midi_value(value);
            set_output_mute(&module_parameters.mixer, normal_value);
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::OutputMixerIsMuted(normal_value),
            );
        }
        CC::SubOscillatorShapeParameter1(value) => {
            let parameter1_value = normalize_midi_value(value);
            let oscillator_index = OscillatorIndex::Sub;
            midi_messages::update_oscillator_parameter_1(
                module_parameters,
                ui_update_sender,
                parameter1_value,
                oscillator_index,
            );
        }
        CC::SubOscillatorShapeParameter2(value) => {
            let parameter2_value = normalize_midi_value(value);
            let oscillator_index = OscillatorIndex::Sub;
            midi_messages::update_oscillator_parameter_2(
                module_parameters,
                ui_update_sender,
                parameter2_value,
                oscillator_index,
            );
        }
        CC::Oscillator1ShapeParameter1(value) => {
            let parameter1_value = normalize_midi_value(value);
            let oscillator_index = OscillatorIndex::One;
            midi_messages::update_oscillator_parameter_1(
                module_parameters,
                ui_update_sender,
                parameter1_value,
                oscillator_index,
            );
        }
        CC::Oscillator1ShapeParameter2(value) => {
            let parameter2_value = normalize_midi_value(value);
            let oscillator_index = OscillatorIndex::One;
            midi_messages::update_oscillator_parameter_2(
                module_parameters,
                ui_update_sender,
                parameter2_value,
                oscillator_index,
            );
        }
        CC::Oscillator2ShapeParameter1(value) => {
            let parameter1_value = normalize_midi_value(value);
            let oscillator_index = OscillatorIndex::Two;
            midi_messages::update_oscillator_parameter_1(
                module_parameters,
                ui_update_sender,
                parameter1_value,
                oscillator_index,
            );
        }
        CC::Oscillator2ShapeParameter2(value) => {
            let parameter2_value = normalize_midi_value(value);
            let oscillator_index = OscillatorIndex::Two;
            midi_messages::update_oscillator_parameter_2(
                module_parameters,
                ui_update_sender,
                parameter2_value,
                oscillator_index,
            );
        }
        CC::Oscillator3ShapeParameter1(value) => {
            let parameter1_value = normalize_midi_value(value);
            let oscillator_index = OscillatorIndex::Three;
            midi_messages::update_oscillator_parameter_1(
                module_parameters,
                ui_update_sender,
                parameter1_value,
                oscillator_index,
            );
        }
        CC::Oscillator3ShapeParameter2(value) => {
            let parameter2_value = normalize_midi_value(value);
            let oscillator_index = OscillatorIndex::Three;
            midi_messages::update_oscillator_parameter_2(
                module_parameters,
                ui_update_sender,
                parameter2_value,
                oscillator_index,
            );
        }
        CC::OscillatorKeySyncEnabled(value) => {
            let is_enabled = midi_value_to_bool(value);
            set_oscillator_key_sync(&module_parameters.oscillators, is_enabled);
            midi_messages::send_ui_update(ui_update_sender, UIUpdates::KeySync(is_enabled));
        }
        CC::SubOscillatorPitchEnvelopeAmount(value) => {
            let pitch_envelope_amount_value = normalize_midi_value(value);
            let oscillator_index = OscillatorIndex::Sub;
            midi_messages::update_oscillator_pitch_amount(
                module_parameters,
                ui_update_sender,
                pitch_envelope_amount_value,
                oscillator_index,
            );
        }
        CC::Oscillator1PitchEnvelopeAmount(value) => {
            let pitch_envelope_amount_value = normalize_midi_value(value);
            let oscillator_index = OscillatorIndex::One;
            midi_messages::update_oscillator_pitch_amount(
                module_parameters,
                ui_update_sender,
                pitch_envelope_amount_value,
                oscillator_index,
            );
        }
        CC::Oscillator2PitchEnvelopeAmount(value) => {
            let pitch_envelope_amount_value = normalize_midi_value(value);
            let oscillator_index = OscillatorIndex::Two;
            midi_messages::update_oscillator_pitch_amount(
                module_parameters,
                ui_update_sender,
                pitch_envelope_amount_value,
                oscillator_index,
            );
        }
        CC::Oscillator3PitchEnvelopeAmount(value) => {
            let pitch_envelope_amount_value = normalize_midi_value(value);
            let oscillator_index = OscillatorIndex::Three;
            midi_messages::update_oscillator_pitch_amount(
                module_parameters,
                ui_update_sender,
                pitch_envelope_amount_value,
                oscillator_index,
            );
        }
        CC::PitchEnvelopeAttackTime(value) => {
            let normal_value = normalize_midi_value(value);
            set_envelope_attack_time(
                &module_parameters.envelopes[EnvelopeIndex::Pitch as usize],
                normal_value,
            );
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::EnvelopeAttackTime(EnvelopeIndex::Pitch as i32, normal_value),
            );
        }
        CC::PitchEnvelopeDecayTime(value) => {
            let normal_value = normalize_midi_value(value);
            set_envelope_decay_time(
                &module_parameters.envelopes[EnvelopeIndex::Pitch as usize],
                normal_value,
            );
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::EnvelopeDecayTime(EnvelopeIndex::Pitch as i32, normal_value),
            );
        }
        CC::PitchEnvelopeSustainLevel(value) => {
            let normal_value = normalize_midi_value(value);
            set_envelope_sustain_level(
                &module_parameters.envelopes[EnvelopeIndex::Pitch as usize],
                normal_value,
            );
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::EnvelopeSustainLevel(EnvelopeIndex::Pitch as i32, normal_value),
            );
        }
        CC::PitchEnvelopeReleaseTime(value) => {
            let normal_value = normalize_midi_value(value);
            set_envelope_release_time(
                &module_parameters.envelopes[EnvelopeIndex::Pitch as usize],
                normal_value,
            );
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::EnvelopeReleaseTime(EnvelopeIndex::Pitch as i32, normal_value),
            );
        }
        CC::PitchEnvelopeInverted(value) => {
            let normal_value = normalize_midi_value(value);
            midi_messages::update_envelope_inverted(
                module_parameters,
                ui_update_sender,
                EnvelopeIndex::Pitch,
                normal_value,
            );
        }
        CC::PortamentoTime(value) => {
            let normal_value = normalize_midi_value(value);
            set_portamento_time(&module_parameters.oscillators, normal_value);

            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::PortamentoTime(normal_value),
            );
        }
        CC::OscillatorHardSync(value) => {
            let is_enabled = midi_value_to_bool(value);
            set_oscillator_hard_sync(&module_parameters.oscillators, is_enabled);

            midi_messages::send_ui_update(ui_update_sender, UIUpdates::HardSync(is_enabled));
        }
        CC::SubOscillatorShape(value) => {
            let normal_value = normalize_midi_value(value);
            let oscillator_index = OscillatorIndex::Sub;
            midi_messages::update_oscillator_shape(
                module_parameters,
                ui_update_sender,
                normal_value,
                oscillator_index,
            );
        }
        CC::Oscillator1Shape(value) => {
            let normal_value = normalize_midi_value(value);
            let oscillator_index = OscillatorIndex::One;
            midi_messages::update_oscillator_shape(
                module_parameters,
                ui_update_sender,
                normal_value,
                oscillator_index,
            );
        }
        CC::Oscillator2Shape(value) => {
            let normal_value = normalize_midi_value(value);
            let oscillator_index = OscillatorIndex::Two;
            midi_messages::update_oscillator_shape(
                module_parameters,
                ui_update_sender,
                normal_value,
                oscillator_index,
            );
        }
        CC::Oscillator3Shape(value) => {
            let normal_value = normalize_midi_value(value);
            let oscillator_index = OscillatorIndex::Three;
            midi_messages::update_oscillator_shape(
                module_parameters,
                ui_update_sender,
                normal_value,
                oscillator_index,
            );
        }
        CC::SubOscillatorCourseTune(value) => {
            let oscillator_index = OscillatorIndex::Sub;
            midi_messages::update_oscillator_course_tune(
                module_parameters,
                ui_update_sender,
                value,
                oscillator_index,
            );
        }
        CC::Oscillator1CourseTune(value) => {
            let oscillator_index = OscillatorIndex::One;
            midi_messages::update_oscillator_course_tune(
                module_parameters,
                ui_update_sender,
                value,
                oscillator_index,
            );
        }
        CC::Oscillator2CourseTune(value) => {
            let oscillator_index = OscillatorIndex::Two;
            midi_messages::update_oscillator_course_tune(
                module_parameters,
                ui_update_sender,
                value,
                oscillator_index,
            );
        }
        CC::Oscillator3CourseTune(value) => {
            let oscillator_index = OscillatorIndex::Three;
            midi_messages::update_oscillator_course_tune(
                module_parameters,
                ui_update_sender,
                value,
                oscillator_index,
            );
        }
        CC::SubOscillatorFineTune(value) => {
            let fine_tune_normal_value = normalize_midi_value(value);
            let oscillator_index = OscillatorIndex::Sub;
            midi_messages::update_oscillator_fine_tune(
                module_parameters,
                ui_update_sender,
                oscillator_index,
                fine_tune_normal_value,
            );
        }
        CC::Oscillator1FineTune(value) => {
            let fine_tune_normal_value = normalize_midi_value(value);
            let oscillator_index = OscillatorIndex::One;
            midi_messages::update_oscillator_fine_tune(
                module_parameters,
                ui_update_sender,
                oscillator_index,
                fine_tune_normal_value,
            );
        }
        CC::Oscillator2FineTune(value) => {
            let fine_tune_normal_value = normalize_midi_value(value);
            let oscillator_index = OscillatorIndex::Two;
            midi_messages::update_oscillator_fine_tune(
                module_parameters,
                ui_update_sender,
                oscillator_index,
                fine_tune_normal_value,
            );
        }
        CC::Oscillator3FineTune(value) => {
            let fine_tune_normal_value = normalize_midi_value(value);
            let oscillator_index = OscillatorIndex::Three;
            midi_messages::update_oscillator_fine_tune(
                module_parameters,
                ui_update_sender,
                oscillator_index,
                fine_tune_normal_value,
            );
        }
        CC::SubOscillatorLevel(value) => {
            let normal_value = normalize_midi_value(value);
            set_oscillator_level(&module_parameters.mixer, OscillatorIndex::Sub, normal_value);
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::OscillatorMixerLevel(OscillatorIndex::Sub as i32, normal_value),
            );
        }
        CC::Oscillator1Level(value) => {
            let normal_value = normalize_midi_value(value);
            set_oscillator_level(&module_parameters.mixer, OscillatorIndex::One, normal_value);
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::OscillatorMixerLevel(OscillatorIndex::One as i32, normal_value),
            );
        }
        CC::Oscillator2Level(value) => {
            let normal_value = normalize_midi_value(value);
            set_oscillator_level(&module_parameters.mixer, OscillatorIndex::Two, normal_value);
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::OscillatorMixerLevel(OscillatorIndex::Two as i32, normal_value),
            );
        }
        CC::Oscillator3Level(value) => {
            let normal_value = normalize_midi_value(value);
            set_oscillator_level(
                &module_parameters.mixer,
                OscillatorIndex::Three,
                normal_value,
            );
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::OscillatorMixerLevel(OscillatorIndex::Three as i32, normal_value),
            );
        }
        CC::SubOscillatorMute(value) => {
            let normal_value = normalize_midi_value(value);
            set_oscillator_mute(&module_parameters.mixer, OscillatorIndex::Sub, normal_value);
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::OscillatorMixerIsMuted(OscillatorIndex::Sub as i32, normal_value),
            );
        }
        CC::Oscillator1Mute(value) => {
            let normal_value = normalize_midi_value(value);
            set_oscillator_mute(&module_parameters.mixer, OscillatorIndex::One, normal_value);
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::OscillatorMixerIsMuted(OscillatorIndex::One as i32, normal_value),
            );
        }
        CC::Oscillator2Mute(value) => {
            let normal_value = normalize_midi_value(value);
            set_oscillator_mute(&module_parameters.mixer, OscillatorIndex::Two, normal_value);
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::OscillatorMixerIsMuted(OscillatorIndex::Two as i32, normal_value),
            );
        }
        CC::Oscillator3Mute(value) => {
            let normal_value = normalize_midi_value(value);
            set_oscillator_mute(
                &module_parameters.mixer,
                OscillatorIndex::Three,
                normal_value,
            );
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::OscillatorMixerIsMuted(OscillatorIndex::Three as i32, normal_value),
            );
        }
        CC::SubOscillatorBalance(value) => {
            let normal_value = normalize_midi_value(value);
            set_oscillator_balance(&module_parameters.mixer, OscillatorIndex::Sub, normal_value);
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::OscillatorMixerBalance(OscillatorIndex::Sub as i32, normal_value),
            );
        }
        CC::Oscillator1Balance(value) => {
            let normal_value = normalize_midi_value(value);
            set_oscillator_balance(&module_parameters.mixer, OscillatorIndex::One, normal_value);
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::OscillatorMixerBalance(OscillatorIndex::One as i32, normal_value),
            );
        }
        CC::Oscillator2Balance(value) => {
            let normal_value = normalize_midi_value(value);
            set_oscillator_balance(&module_parameters.mixer, OscillatorIndex::Two, normal_value);
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::OscillatorMixerBalance(OscillatorIndex::Two as i32, normal_value),
            );
        }
        CC::Oscillator3Balance(value) => {
            let normal_value = normalize_midi_value(value);
            set_oscillator_balance(
                &module_parameters.mixer,
                OscillatorIndex::Three,
                normal_value,
            );
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::OscillatorMixerBalance(OscillatorIndex::Three as i32, normal_value),
            );
        }
        CC::SustainPedal(value) => {
            let normal_value = normalize_midi_value(value);
            set_envelope_sustain_pedal(&module_parameters.envelopes, normal_value);
            midi_messages::send_ui_update(ui_update_sender, UIUpdates::SustainPedal(normal_value));
        }
        CC::PortamentoEnabled(value) => {
            let normal_value = normalize_midi_value(value);
            set_portamento_enabled(&module_parameters.oscillators, normal_value);

            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::PortamentoEnabled(normal_value),
            );
        }
        CC::SubOscillatorClipBoost(value) => {
            let boost_level = normalize_midi_value(value);
            set_oscillator_clip_boost(
                &module_parameters.oscillators[OscillatorIndex::Sub as usize],
                boost_level,
            );
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::OscillatorClipperBoost(OscillatorIndex::Sub as i32, boost_level),
            );
        }
        CC::Oscillator1ClipBoost(value) => {
            let boost_level = normalize_midi_value(value);
            set_oscillator_clip_boost(
                &module_parameters.oscillators[OscillatorIndex::One as usize],
                normalize_midi_value(value),
            );
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::OscillatorClipperBoost(OscillatorIndex::One as i32, boost_level),
            );
        }
        CC::Oscillator2ClipBoost(value) => {
            let boost_level = normalize_midi_value(value);
            set_oscillator_clip_boost(
                &module_parameters.oscillators[OscillatorIndex::Two as usize],
                normalize_midi_value(value),
            );

            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::OscillatorClipperBoost(OscillatorIndex::Two as i32, boost_level),
            );
        }
        CC::Oscillator3ClipBoost(value) => {
            let boost_level = normalize_midi_value(value);
            set_oscillator_clip_boost(
                &module_parameters.oscillators[OscillatorIndex::Three as usize],
                normalize_midi_value(value),
            );
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::OscillatorClipperBoost(OscillatorIndex::Three as i32, boost_level),
            );
        }
        CC::FilterPoles(value) => {
            let normal_value = normalize_midi_value(value);
            set_filter_poles(&module_parameters.filter, normal_value);
            midi_messages::send_ui_update(ui_update_sender, UIUpdates::FilterPoles(normal_value));
        }
        CC::FilterResonance(value) => {
            let normal_value = normalize_midi_value(value);
            set_filter_resonance(&module_parameters.filter, normal_value);
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::FilterResonance(normal_value),
            );
        }
        CC::AmpEGReleaseTime(value) => {
            let normal_value = normalize_midi_value(value);
            set_envelope_release_time(
                &module_parameters.envelopes[EnvelopeIndex::Amp as usize],
                normal_value,
            );
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::EnvelopeReleaseTime(EnvelopeIndex::Amp as i32, normal_value),
            );
        }
        CC::AmpEGAttackTime(value) => {
            let normal_value = normalize_midi_value(value);
            set_envelope_attack_time(
                &module_parameters.envelopes[EnvelopeIndex::Amp as usize],
                normal_value,
            );
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::EnvelopeAttackTime(EnvelopeIndex::Amp as i32, normal_value),
            );
        }
        CC::FilterCutoff(value) => {
            let normal_value = normalize_midi_value(value);
            set_filter_cutoff(&module_parameters.filter, normal_value);
            midi_messages::send_ui_update(ui_update_sender, UIUpdates::FilterCutoff(normal_value));
        }
        CC::AmpEGDecayTime(value) => {
            let normal_value = normalize_midi_value(value);
            set_envelope_decay_time(
                &module_parameters.envelopes[EnvelopeIndex::Amp as usize],
                normal_value,
            );
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::EnvelopeDecayTime(EnvelopeIndex::Amp as i32, normal_value),
            );
        }
        CC::AmpEGSustainLevel(value) => {
            let normal_value = normalize_midi_value(value);
            set_envelope_sustain_level(
                &module_parameters.envelopes[EnvelopeIndex::Amp as usize],
                normal_value,
            );

            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::EnvelopeSustainLevel(EnvelopeIndex::Amp as i32, normal_value),
            );
        }
        CC::AmpEGInverted(value) => {
            let normal_value = normalize_midi_value(value);
            midi_messages::update_envelope_inverted(
                module_parameters,
                ui_update_sender,
                EnvelopeIndex::Amp,
                normal_value,
            );
        }
        CC::FilterEnvelopeAttackTime(value) => {
            let normal_value = normalize_midi_value(value);
            set_envelope_attack_time(
                &module_parameters.envelopes[EnvelopeIndex::Filter as usize],
                normal_value,
            );
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::EnvelopeAttackTime(EnvelopeIndex::Filter as i32, normal_value),
            );
        }
        CC::FilterEnvelopeDecayTime(value) => {
            let normal_value = normalize_midi_value(value);
            set_envelope_decay_time(
                &module_parameters.envelopes[EnvelopeIndex::Filter as usize],
                normal_value,
            );
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::EnvelopeDecayTime(EnvelopeIndex::Filter as i32, normal_value),
            );
        }
        CC::FilterEnvelopeSustainLevel(value) => {
            let normal_value = normalize_midi_value(value);
            set_envelope_sustain_level(
                &module_parameters.envelopes[EnvelopeIndex::Filter as usize],
                normal_value,
            );
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::EnvelopeSustainLevel(EnvelopeIndex::Filter as i32, normal_value),
            );
        }
        CC::FilterEnvelopeReleaseTime(value) => {
            let normal_value = normalize_midi_value(value);
            set_envelope_release_time(
                &module_parameters.envelopes[EnvelopeIndex::Filter as usize],
                normal_value,
            );
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::EnvelopeReleaseTime(EnvelopeIndex::Filter as i32, normal_value),
            );
        }
        CC::FilterEnvelopeInverted(value) => {
            let normal_value = normalize_midi_value(value);
            midi_messages::update_envelope_inverted(
                module_parameters,
                ui_update_sender,
                EnvelopeIndex::Filter,
                normal_value,
            );
        }
        CC::FilterEnvelopeAmount(value) => {
            let normal_value = normalize_midi_value(value);
            set_envelope_amount(
                &module_parameters.envelopes[EnvelopeIndex::Filter as usize],
                normal_value,
            );
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::FilterEnvelopeAmount(normal_value),
            );
        }
        CC::KeyTrackingAmount(value) => {
            let normal_value = normalize_midi_value(value);
            set_key_tracking_amount(&module_parameters.filter, normal_value);
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::FilterKeyTracking(normal_value),
            );
        }
        CC::ModWheelLFOClockSync(value) => {
            let is_enabled = midi_value_to_bool(value);

            set_lfo_clock_sync(
                &module_parameters.lfos[LfoIndex::ModWheel as usize],
                is_enabled,
            );

            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::LFOClockSync(LfoIndex::ModWheel as i32, is_enabled),
            );
        }
        CC::ModWheelLFOFrequency(value) => {
            let normal_value = normalize_midi_value(value);
            set_lfo_frequency(
                &module_parameters.lfos[LfoIndex::ModWheel as usize],
                normal_value,
            );

            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::LFOFrequency(LfoIndex::ModWheel as i32, normal_value),
            );
        }
        CC::ModWheelLFOCenterValue(value) => {
            let normal_value = normalize_midi_value(value);
            set_lfo_center_value(
                &module_parameters.lfos[LfoIndex::ModWheel as usize],
                normal_value,
            );
        }
        CC::ModWheelLFORange(value) => {
            let normal_value = normalize_midi_value(value);
            set_lfo_range(
                &module_parameters.lfos[LfoIndex::ModWheel as usize],
                normal_value,
            );
        }
        CC::ModWheelLFOWaveShape(value) => {
            let normal_value = normalize_midi_value(value);
            set_lfo_wave_shape(
                &module_parameters.lfos[LfoIndex::ModWheel as usize],
                normal_value,
            );

            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::LFOWaveShape(LfoIndex::ModWheel as i32, normal_value),
            );
        }
        CC::ModWheelLFOPhase(value) => {
            let normal_value = normalize_midi_value(value);
            set_lfo_phase(
                &module_parameters.lfos[LfoIndex::ModWheel as usize],
                normal_value,
            );

            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::LFOPhase(LfoIndex::ModWheel as i32, normal_value),
            );
        }
        CC::ModWheelLFOReset => {
            set_lfo_phase_reset(&module_parameters.lfos[LfoIndex::ModWheel as usize]);
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::LFOPhase(LfoIndex::ModWheel as i32, Defaults::LFO_PHASE),
            );
        }
        CC::FilterModLFOFrequency(value) => {
            let normal_value = normalize_midi_value(value);
            set_lfo_frequency(
                &module_parameters.lfos[LfoIndex::Filter as usize],
                normal_value,
            );

            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::LFOFrequency(LfoIndex::Filter as i32, normal_value),
            );
        }
        CC::FilterModLFOAmount(value) => {
            let normal_value = normalize_midi_value(value);
            set_lfo_range(
                &module_parameters.lfos[LfoIndex::Filter as usize],
                normal_value,
            );
            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::FilterLFOAmount(normal_value),
            );
        }
        CC::FilterModLFOWaveShape(value) => {
            let normal_value = normalize_midi_value(value);
            set_lfo_wave_shape(
                &module_parameters.lfos[LfoIndex::Filter as usize],
                normal_value,
            );

            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::LFOWaveShape(LfoIndex::Filter as i32, normal_value),
            );
        }
        CC::FilterModLFOPhase(value) => {
            let normal_value = normalize_midi_value(value);
            set_lfo_phase(
                &module_parameters.lfos[LfoIndex::Filter as usize],
                normal_value,
            );

            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::LFOPhase(LfoIndex::Filter as i32, normal_value),
            );
        }
        CC::FilterModLFOReset => {
            set_lfo_phase_reset(&module_parameters.lfos[LfoIndex::Filter as usize]);

            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::LFOPhase(LfoIndex::Filter as i32, Defaults::LFO_PHASE),
            );
        }
        CC::FilterModLFOClockSync(value) => {
            let is_enabled = midi_value_to_bool(value);

            set_lfo_clock_sync(
                &module_parameters.lfos[LfoIndex::Filter as usize],
                is_enabled,
            );

            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::LFOClockSync(LfoIndex::Filter as i32, is_enabled),
            );
        }
        CC::FilterModLFOKeySync(value) => {
            let is_enabled = midi_value_to_bool(value);

            set_lfo_key_sync(
                &module_parameters.lfos[LfoIndex::Filter as usize],
                is_enabled,
            );

            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::LFOKeySync(LfoIndex::Filter as i32, is_enabled),
            );
        }
        CC::ModWheelLFOKeySync(value) => {
            let is_enabled = midi_value_to_bool(value);

            set_lfo_key_sync(
                &module_parameters.lfos[LfoIndex::ModWheel as usize],
                is_enabled,
            );

            midi_messages::send_ui_update(
                ui_update_sender,
                UIUpdates::LFOKeySync(LfoIndex::ModWheel as i32, is_enabled),
            );
        }
        CC::AllNotesOff => {
            midi_messages::process_midi_reset_message(module_parameters);
        }
    }
}

// This function has to match every effects CC value, so it is going to be very long.
#[allow(clippy::too_many_lines)]
pub fn process_midi_effects_cc_values(
    cc_value: FxCC,
    module_parameters: &Arc<ModuleParameters>,
    ui_update_sender: &Sender<UIUpdates>,
) {
    log::trace!(target: "synthesizer::midi", "Effects CC received: {cc_value:?}");
    let effect_index = match cc_value {
        FxCC::SaturationEnabled(value) => {
            set_effect_is_enabled(
                &module_parameters.effects,
                EffectIndex::Saturation,
                midi_value_to_bool(value),
            );
            EffectIndex::Saturation
        }
        FxCC::SaturationParam1(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Saturation,
                0,
                normal_value,
            );
            EffectIndex::Saturation
        }
        FxCC::SaturationParam2(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Saturation,
                1,
                normal_value,
            );
            EffectIndex::Saturation
        }
        FxCC::SaturationParam3(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Saturation,
                2,
                normal_value,
            );
            EffectIndex::Saturation
        }
        FxCC::SaturationParam4(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Saturation,
                3,
                normal_value,
            );
            EffectIndex::Saturation
        }
        FxCC::CompressorEnabled(value) => {
            set_effect_is_enabled(
                &module_parameters.effects,
                EffectIndex::Compressor,
                midi_value_to_bool(value),
            );
            EffectIndex::Compressor
        }
        FxCC::CompressorParam1(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Compressor,
                0,
                normal_value,
            );
            EffectIndex::Compressor
        }
        FxCC::CompressorParam2(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Compressor,
                1,
                normal_value,
            );
            EffectIndex::Compressor
        }
        FxCC::CompressorParam3(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Compressor,
                2,
                normal_value,
            );
            EffectIndex::Compressor
        }
        FxCC::CompressorParam4(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Compressor,
                3,
                normal_value,
            );
            EffectIndex::Compressor
        }
        FxCC::WaveFolderEnabled(value) => {
            set_effect_is_enabled(
                &module_parameters.effects,
                EffectIndex::WaveFolder,
                midi_value_to_bool(value),
            );
            EffectIndex::WaveFolder
        }
        FxCC::WaveFolderParam1(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::WaveFolder,
                0,
                normal_value,
            );
            EffectIndex::WaveFolder
        }
        FxCC::WaveFolderParam2(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::WaveFolder,
                1,
                normal_value,
            );
            EffectIndex::WaveFolder
        }
        FxCC::WaveFolderParam3(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::WaveFolder,
                2,
                normal_value,
            );
            EffectIndex::WaveFolder
        }
        FxCC::WaveFolderParam4(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::WaveFolder,
                3,
                normal_value,
            );
            EffectIndex::WaveFolder
        }
        FxCC::BitCrusherEnabled(value) => {
            set_effect_is_enabled(
                &module_parameters.effects,
                EffectIndex::BitCrusher,
                midi_value_to_bool(value),
            );
            EffectIndex::BitCrusher
        }
        FxCC::BitCrusherParam1(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::BitCrusher,
                0,
                normal_value,
            );
            EffectIndex::BitCrusher
        }
        FxCC::BitCrusherParam2(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::BitCrusher,
                1,
                normal_value,
            );
            EffectIndex::BitCrusher
        }
        FxCC::BitCrusherParam3(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::BitCrusher,
                2,
                normal_value,
            );
            EffectIndex::BitCrusher
        }
        FxCC::BitCrusherParam4(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::BitCrusher,
                3,
                normal_value,
            );
            EffectIndex::BitCrusher
        }
        FxCC::ClipperEnabled(value) => {
            set_effect_is_enabled(
                &module_parameters.effects,
                EffectIndex::Clipper,
                midi_value_to_bool(value),
            );
            EffectIndex::Clipper
        }
        FxCC::ClipperParam1(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Clipper,
                0,
                normal_value,
            );
            EffectIndex::Clipper
        }
        FxCC::ClipperParam2(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Clipper,
                1,
                normal_value,
            );
            EffectIndex::Clipper
        }
        FxCC::ClipperParam3(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Clipper,
                2,
                normal_value,
            );
            EffectIndex::Clipper
        }
        FxCC::ClipperParam4(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Clipper,
                3,
                normal_value,
            );
            EffectIndex::Clipper
        }
        FxCC::GateEnabled(value) => {
            set_effect_is_enabled(
                &module_parameters.effects,
                EffectIndex::Gate,
                midi_value_to_bool(value),
            );
            EffectIndex::Gate
        }
        FxCC::GateParam1(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Gate,
                0,
                normal_value,
            );
            EffectIndex::Gate
        }
        FxCC::GateParam2(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Gate,
                1,
                normal_value,
            );
            EffectIndex::Gate
        }
        FxCC::GateParam3(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Gate,
                2,
                normal_value,
            );
            EffectIndex::Gate
        }
        FxCC::GateParam4(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Gate,
                3,
                normal_value,
            );
            EffectIndex::Gate
        }
        FxCC::WaveRectifierEnabled(value) => {
            set_effect_is_enabled(
                &module_parameters.effects,
                EffectIndex::Rectifier,
                midi_value_to_bool(value),
            );
            EffectIndex::Rectifier
        }
        FxCC::WaveRectifierParam1(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Rectifier,
                0,
                normal_value,
            );
            EffectIndex::Rectifier
        }
        FxCC::WaveRectifierParam2(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Rectifier,
                1,
                normal_value,
            );
            EffectIndex::Rectifier
        }
        FxCC::WaveRectifierParam3(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Rectifier,
                2,
                normal_value,
            );
            EffectIndex::Rectifier
        }
        FxCC::WaveRectifierParam4(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Rectifier,
                3,
                normal_value,
            );
            EffectIndex::Rectifier
        }
        FxCC::ChorusEnabled(value) => {
            set_effect_is_enabled(
                &module_parameters.effects,
                EffectIndex::Chorus,
                midi_value_to_bool(value),
            );
            EffectIndex::Chorus
        }
        FxCC::ChorusParam1(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Chorus,
                0,
                normal_value,
            );
            EffectIndex::Chorus
        }
        FxCC::ChorusParam2(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Chorus,
                1,
                normal_value,
            );
            EffectIndex::Chorus
        }
        FxCC::ChorusParam3(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Chorus,
                2,
                normal_value,
            );
            EffectIndex::Chorus
        }
        FxCC::ChorusParam4(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Chorus,
                3,
                normal_value,
            );
            EffectIndex::Chorus
        }
        FxCC::FlangerEnabled(value) => {
            set_effect_is_enabled(
                &module_parameters.effects,
                EffectIndex::Flanger,
                midi_value_to_bool(value),
            );
            EffectIndex::Flanger
        }
        FxCC::FlangerParam1(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Flanger,
                0,
                normal_value,
            );
            EffectIndex::Flanger
        }
        FxCC::FlangerParam2(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Flanger,
                1,
                normal_value,
            );
            EffectIndex::Flanger
        }
        FxCC::FlangerParam3(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Flanger,
                2,
                normal_value,
            );
            EffectIndex::Flanger
        }
        FxCC::FlangerParam4(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Flanger,
                3,
                normal_value,
            );
            EffectIndex::Flanger
        }
        FxCC::PhaserEnabled(value) => {
            set_effect_is_enabled(
                &module_parameters.effects,
                EffectIndex::Phaser,
                midi_value_to_bool(value),
            );
            EffectIndex::Phaser
        }
        FxCC::PhaserParam1(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Phaser,
                0,
                normal_value,
            );
            EffectIndex::Phaser
        }
        FxCC::PhaserParam2(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Phaser,
                1,
                normal_value,
            );
            EffectIndex::Phaser
        }
        FxCC::PhaserParam3(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Phaser,
                2,
                normal_value,
            );
            EffectIndex::Phaser
        }
        FxCC::PhaserParam4(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Phaser,
                3,
                normal_value,
            );
            EffectIndex::Phaser
        }
        FxCC::AutoPanEnabled(value) => {
            set_effect_is_enabled(
                &module_parameters.effects,
                EffectIndex::AutoPan,
                midi_value_to_bool(value),
            );
            EffectIndex::AutoPan
        }
        FxCC::AutoPanParam1(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::AutoPan,
                0,
                normal_value,
            );
            EffectIndex::AutoPan
        }
        FxCC::AutoPanParam2(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::AutoPan,
                1,
                normal_value,
            );
            EffectIndex::AutoPan
        }
        FxCC::AutoPanParam3(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::AutoPan,
                2,
                normal_value,
            );
            EffectIndex::AutoPan
        }
        FxCC::AutoPanParam4(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::AutoPan,
                3,
                normal_value,
            );
            EffectIndex::AutoPan
        }
        FxCC::TremoloEnabled(value) => {
            set_effect_is_enabled(
                &module_parameters.effects,
                EffectIndex::Tremolo,
                midi_value_to_bool(value),
            );
            EffectIndex::Tremolo
        }
        FxCC::TremoloParam1(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Tremolo,
                0,
                normal_value,
            );
            EffectIndex::Tremolo
        }
        FxCC::TremoloParam2(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Tremolo,
                1,
                normal_value,
            );
            EffectIndex::Tremolo
        }
        FxCC::TremoloParam3(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Tremolo,
                2,
                normal_value,
            );
            EffectIndex::Tremolo
        }
        FxCC::TremoloParam4(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Tremolo,
                3,
                normal_value,
            );
            EffectIndex::Tremolo
        }
        FxCC::DelayEnabled(value) => {
            set_effect_is_enabled(
                &module_parameters.effects,
                EffectIndex::Delay,
                midi_value_to_bool(value),
            );
            EffectIndex::Delay
        }
        FxCC::DelayParam1(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Delay,
                0,
                normal_value,
            );
            EffectIndex::Delay
        }
        FxCC::DelayParam2(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Delay,
                1,
                normal_value,
            );
            EffectIndex::Delay
        }
        FxCC::DelayParam3(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Delay,
                2,
                normal_value,
            );
            EffectIndex::Delay
        }
        FxCC::DelayParam4(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Delay,
                3,
                normal_value,
            );
            EffectIndex::Delay
        }
        FxCC::ReverbEnabled(value) => {
            set_effect_is_enabled(
                &module_parameters.effects,
                EffectIndex::Reverb,
                midi_value_to_bool(value),
            );
            EffectIndex::Reverb
        }
        FxCC::ReverbParam1(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Reverb,
                0,
                normal_value,
            );
            EffectIndex::Reverb
        }
        FxCC::ReverbParam2(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Reverb,
                1,
                normal_value,
            );
            EffectIndex::Reverb
        }
        FxCC::ReverbParam3(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Reverb,
                2,
                normal_value,
            );
            EffectIndex::Reverb
        }
        FxCC::ReverbParam4(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Reverb,
                3,
                normal_value,
            );
            EffectIndex::Reverb
        }
        FxCC::FilterEnabled(value) => {
            set_effect_is_enabled(
                &module_parameters.effects,
                EffectIndex::Filter,
                midi_value_to_bool(value),
            );
            EffectIndex::Filter
        }
        FxCC::FilterParam1(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Filter,
                0,
                normal_value,
            );
            EffectIndex::Filter
        }
        FxCC::FilterParam2(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Filter,
                1,
                normal_value,
            );
            EffectIndex::Filter
        }
        FxCC::FilterParam3(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Filter,
                2,
                normal_value,
            );
            EffectIndex::Filter
        }
        FxCC::FilterParam4(value) => {
            let normal_value = normalize_midi_value(value);
            set_effect_parameter(
                &module_parameters.effects,
                EffectIndex::Filter,
                3,
                normal_value,
            );
            EffectIndex::Filter
        }
    };
    send_effects_ui_updates(module_parameters, effect_index, ui_update_sender);
}

fn send_effects_ui_updates(
    module_parameters: &Arc<ModuleParameters>,
    effect_index: EffectIndex,
    ui_update_sender: &Sender<UIUpdates>,
) {
    let effect = &module_parameters.effects[effect_index as usize];

    let mut parameters = vec![];
    for parameter in &effect.parameters {
        parameters.push(parameter.load());
    }

    midi_messages::send_ui_update(
        ui_update_sender,
        UIUpdates::Effect(
            effect.index.load(Relaxed),
            effect.is_enabled.load(Relaxed),
            parameters[0],
            parameters[1],
            parameters[2],
            parameters[3],
        ),
    );
}
