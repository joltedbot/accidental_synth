use crate::AccidentalSynth;
use crate::ui::ParameterValues;
use crate::ui::constants::MAX_PHASE_VALUE;
use crate::ui::set_slint_values::{
    set_audio_device_channel_indexes, set_audio_device_channel_list, set_audio_device_values,
    set_clock_source_is_midi, set_effect_values, set_envelope_inverted, set_envelope_legato,
    set_envelope_stage_value, set_filter_cutoff_values, set_filter_options_values,
    set_global_options_values, set_internal_clock_bpm, set_lfo_center_value_display,
    set_lfo_frequency_display, set_lfo_phase_display, set_lfo_range_display, set_lfo_values,
    set_midi_clock_value, set_midi_port_values, set_midi_screen_values, set_mod_matrix_values,
    set_oscillator_fine_tune_display, set_oscillator_mixer_values, set_oscillator_values,
    set_output_mixer_values, set_patch_delete_status, set_patch_list, set_patch_save_status,
    set_user_patch_list,
};
use crate::ui::{push_values_to_ui, update_ui_values_from_module_parameters};
use accsyn_core::casting::{f32_to_i32_clamped, u32_to_i32_clamped};
use accsyn_core::defaults::Defaults;
use accsyn_core::math::{normalize_lfo_center_value, normalize_lfo_range_value};
use accsyn_core::synth_events::{EnvelopeIndex, LfoIndex};
use accsyn_core::ui_events::{EnvelopeStage, UIUpdates};
use accsyn_engine::modules::mod_matrix::Destination;
use accsyn_engine::synthesizer::clock::ClockParameters;
use accsyn_engine::synthesizer::midi_value_converters::{
    exponential_curve_filter_cutoff_from_normal_value,
    exponential_curve_lfo_frequency_from_normal_value, normal_value_to_bool,
    normal_value_to_number_of_filter_poles, normal_value_to_unsigned_integer_range,
    normal_value_to_wave_shape_index,
};
use accsyn_engine::synthesizer::patches::{Patches, get_module_parameters_from_patch_index};
use crossbeam_channel::Receiver;
use slint::Weak;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

#[allow(clippy::too_many_lines)]
pub fn start_ui_update_listener(
    ui_update_receiver: Receiver<UIUpdates>,
    ui_weak: &Weak<AccidentalSynth>,
    parameter_values: &Arc<Mutex<ParameterValues>>,
    clock_parameters: &Arc<ClockParameters>,
    patches: Arc<Mutex<Patches>>,
) {
    let thread_parameter_values = parameter_values.clone();
    let thread_clock_parameters = clock_parameters.clone();
    let ui_weak_thread = ui_weak.clone();

    thread::spawn(move || {
        log::debug!(target: "ui::update_listener", "start_ui_update_listener(): spawned thread to receive ui update events");
        while let Ok(update) = ui_update_receiver.recv() {
            let mut values = thread_parameter_values
                .lock()
                .unwrap_or_else(PoisonError::into_inner);

            log::debug!(target: "ui::update", "{update:?}");

            match update {
                UIUpdates::MidiScreen(message) => {
                    let midi_screen_values = &mut values.midi_screen;
                    set_midi_screen_values(&ui_weak_thread, midi_screen_values, message);
                }
                UIUpdates::ClockBPM(bpm) => {
                    set_midi_clock_value(&ui_weak_thread, bpm);
                }
                UIUpdates::MidiPortList(port_list) => {
                    let midi_port_values = &mut values.midi_port;
                    midi_port_values.input_ports = port_list;
                    set_midi_port_values(&ui_weak_thread, &values.midi_port);
                }
                UIUpdates::MidiPortIndex(index) => {
                    let midi_port_values = &mut values.midi_port;
                    midi_port_values.input_port_index = index;
                    set_midi_port_values(&ui_weak_thread, &values.midi_port);
                }
                UIUpdates::MidiInputChannelIndex(index) => {
                    let midi_port_values = &mut values.midi_port;
                    midi_port_values.input_channel_index = index;
                    set_midi_port_values(&ui_weak_thread, &values.midi_port);
                }
                UIUpdates::MidiEffectsChannelIndex(index) => {
                    let midi_port_values = &mut values.midi_port;
                    midi_port_values.effects_channel_index = index;
                    set_midi_port_values(&ui_weak_thread, &values.midi_port);
                }
                UIUpdates::AudioDeviceList(device_list) => {
                    let audio_device_values = &mut values.audio_device;
                    audio_device_values.output_devices = device_list;
                    set_audio_device_values(&ui_weak_thread, audio_device_values);
                }
                UIUpdates::AudioDeviceIndex(index) => {
                    let audio_device_values = &mut values.audio_device;
                    audio_device_values.output_device_index = index;
                    set_audio_device_values(&ui_weak_thread, audio_device_values);
                }
                UIUpdates::AudioDeviceChannelCount(count) => {
                    set_audio_device_channel_list(&ui_weak_thread, &mut values.audio_device, count);
                }
                UIUpdates::AudioDeviceChannelIndexes { left, right } => {
                    set_audio_device_channel_indexes(
                        &ui_weak_thread,
                        &mut values.audio_device,
                        left,
                        right,
                    );
                }
                UIUpdates::AudioDeviceSampleRateIndex(index) => {
                    let audio_device_values = &mut values.audio_device;
                    audio_device_values.sample_rate_index = index;
                    set_audio_device_values(&ui_weak_thread, audio_device_values);
                }
                UIUpdates::AudioDeviceBufferSizeIndex(index) => {
                    let audio_device_values = &mut values.audio_device;
                    audio_device_values.buffer_size_index = index;
                    set_audio_device_values(&ui_weak_thread, audio_device_values);
                }
                UIUpdates::OscillatorWaveShape(oscillator_index, shape_index) => {
                    let oscillator_values = &mut values.oscillators;
                    #[allow(clippy::cast_sign_loss)]
                    // Slint oscillator_index is always non-negative
                    let idx = oscillator_index as usize;
                    oscillator_values[idx].wave_shape_index = shape_index;
                    set_oscillator_values(&ui_weak_thread, &values.oscillators);
                }
                UIUpdates::OscillatorFineTune(oscillator_index, normal_value, cents) => {
                    let oscillator_values = &mut values.oscillators;
                    #[allow(clippy::cast_sign_loss)]
                    // Slint oscillator_index is always non-negative
                    let idx = oscillator_index as usize;
                    oscillator_values[idx].fine_tune = normal_value;
                    set_oscillator_values(&ui_weak_thread, &values.oscillators);

                    set_oscillator_fine_tune_display(
                        &ui_weak_thread,
                        &mut values.oscillator_fine_tune,
                        oscillator_index,
                        cents,
                    );
                }
                UIUpdates::OscillatorFineTuneCents(oscillator_index, cents) => {
                    set_oscillator_fine_tune_display(
                        &ui_weak_thread,
                        &mut values.oscillator_fine_tune,
                        oscillator_index,
                        cents,
                    );
                }
                UIUpdates::OscillatorCourseTune(oscillator_index, intervals) => {
                    let oscillator_values = &mut values.oscillators;
                    #[allow(clippy::cast_sign_loss)]
                    // Slint oscillator_index is always non-negative
                    let idx = oscillator_index as usize;
                    oscillator_values[idx].course_tune = intervals;

                    set_oscillator_values(&ui_weak_thread, &values.oscillators);
                }
                UIUpdates::OscillatorClipperBoost(oscillator_index, level) => {
                    let oscillator_values = &mut values.oscillators;
                    #[allow(clippy::cast_sign_loss)]
                    // Slint oscillator_index is always non-negative
                    let idx = oscillator_index as usize;
                    oscillator_values[idx].clipper_boost = level;

                    set_oscillator_values(&ui_weak_thread, &values.oscillators);
                }
                UIUpdates::OscillatorParameter1(oscillator_index, value) => {
                    let oscillator_values = &mut values.oscillators;
                    #[allow(clippy::cast_sign_loss)]
                    // Slint oscillator_index is always non-negative
                    let idx = oscillator_index as usize;
                    oscillator_values[idx].parameter1 = value;

                    set_oscillator_values(&ui_weak_thread, &values.oscillators);
                }
                UIUpdates::OscillatorParameter2(oscillator_index, value) => {
                    let oscillator_values = &mut values.oscillators;
                    #[allow(clippy::cast_sign_loss)]
                    // Slint oscillator_index is always non-negative
                    let idx = oscillator_index as usize;
                    oscillator_values[idx].parameter2 = value;

                    set_oscillator_values(&ui_weak_thread, &values.oscillators);
                }
                UIUpdates::OscillatorParameter3(oscillator_index, value) => {
                    let oscillator_values = &mut values.oscillators;
                    #[allow(clippy::cast_sign_loss)]
                    // Slint oscillator_index is always non-negative
                    let idx = oscillator_index as usize;
                    oscillator_values[idx].parameter3 = value;

                    set_oscillator_values(&ui_weak_thread, &values.oscillators);
                }
                UIUpdates::OscillatorPitchEnvelopeAmount(oscillator_index, value) => {
                    let oscillator_values = &mut values.oscillators;
                    #[allow(clippy::cast_sign_loss)]
                    // Slint oscillator_index is always non-negative
                    let idx = oscillator_index as usize;
                    oscillator_values[idx].pitch_envelope_amount = value;

                    set_oscillator_values(&ui_weak_thread, &values.oscillators);
                }
                UIUpdates::LFOFrequency(lfo_index, value) => {
                    if let Some(lfo_index) = LfoIndex::from_i32(lfo_index) {
                        let lfo_values = match lfo_index {
                            LfoIndex::Vibrato => &mut values.vibrato_lfo,
                            LfoIndex::Lfo1 => &mut values.lfo1,
                            LfoIndex::Lfo2 => &mut values.lfo2,
                        };
                        lfo_values.frequency = value;
                        set_lfo_values(&ui_weak_thread, lfo_index, lfo_values);
                        let lfo_display_value =
                            exponential_curve_lfo_frequency_from_normal_value(value);
                        set_lfo_frequency_display(&ui_weak_thread, lfo_index, lfo_display_value);
                    }
                }
                UIUpdates::LFOFrequencyDisplay(lfo_index, value) => {
                    if let Some(lfo_index) = LfoIndex::from_i32(lfo_index) {
                        set_lfo_frequency_display(&ui_weak_thread, lfo_index, value);
                    }
                }
                UIUpdates::LFOClockSyncIntervalDisplay(lfo_index, value) => {
                    if let Some(lfo_index) = LfoIndex::from_i32(lfo_index) {
                        let lfo_values = match lfo_index {
                            LfoIndex::Vibrato => &mut values.vibrato_lfo,
                            LfoIndex::Lfo1 => &mut values.lfo1,
                            LfoIndex::Lfo2 => &mut values.lfo2,
                        };
                        lfo_values.thirty_second_notes = value;
                        set_lfo_values(&ui_weak_thread, lfo_index, lfo_values);
                    }
                }

                UIUpdates::LFOWaveShape(lfo_index, value) => {
                    if let Some(lfo_index) = LfoIndex::from_i32(lfo_index) {
                        let lfo_values = match lfo_index {
                            LfoIndex::Vibrato => &mut values.vibrato_lfo,
                            LfoIndex::Lfo1 => &mut values.lfo1,
                            LfoIndex::Lfo2 => &mut values.lfo2,
                        };
                        lfo_values.wave_shape_index =
                            i32::from(normal_value_to_wave_shape_index(value));
                        set_lfo_values(&ui_weak_thread, lfo_index, lfo_values);
                    }
                }
                UIUpdates::LFOPhase(lfo_index, value) => {
                    if let Some(lfo_index) = LfoIndex::from_i32(lfo_index) {
                        let lfo_values = match lfo_index {
                            LfoIndex::Vibrato => &mut values.vibrato_lfo,
                            LfoIndex::Lfo1 => &mut values.lfo1,
                            LfoIndex::Lfo2 => &mut values.lfo2,
                        };
                        lfo_values.phase = value;
                        set_lfo_values(&ui_weak_thread, lfo_index, lfo_values);

                        // Bounded to [0, MAX_PHASE_VALUE] (0–360 degrees), safely within i32 range
                        let lfo_display_value =
                            f32_to_i32_clamped((value * MAX_PHASE_VALUE).ceil());
                        set_lfo_phase_display(&ui_weak_thread, lfo_index, lfo_display_value);
                    }
                }
                UIUpdates::LFOClockSync(lfo_index, value) => {
                    if let Some(lfo_index) = LfoIndex::from_i32(lfo_index) {
                        let lfo_values = match lfo_index {
                            LfoIndex::Vibrato => &mut values.vibrato_lfo,
                            LfoIndex::Lfo1 => &mut values.lfo1,
                            LfoIndex::Lfo2 => &mut values.lfo2,
                        };
                        lfo_values.clock_synced = value;
                        set_lfo_values(&ui_weak_thread, lfo_index, lfo_values);
                    }
                }
                UIUpdates::LFOKeySync(lfo_index, value) => {
                    if let Some(lfo_index) = LfoIndex::from_i32(lfo_index) {
                        let lfo_values = match lfo_index {
                            LfoIndex::Vibrato => &mut values.vibrato_lfo,
                            LfoIndex::Lfo1 => &mut values.lfo1,
                            LfoIndex::Lfo2 => &mut values.lfo2,
                        };
                        lfo_values.key_synced = value;
                        set_lfo_values(&ui_weak_thread, lfo_index, lfo_values);
                    }
                }
                UIUpdates::LFOCenterValue(lfo_index, value) => {
                    let normalized_value = normalize_lfo_center_value(value);
                    if let Some(lfo_index) = LfoIndex::from_i32(lfo_index) {
                        let lfo_values = match lfo_index {
                            LfoIndex::Vibrato => &mut values.vibrato_lfo,
                            LfoIndex::Lfo1 => &mut values.lfo1,
                            LfoIndex::Lfo2 => &mut values.lfo2,
                        };
                        lfo_values.center_value = normalized_value;
                        set_lfo_values(&ui_weak_thread, lfo_index, lfo_values);
                        set_lfo_center_value_display(&ui_weak_thread, lfo_index, value);
                    }
                }
                UIUpdates::LFORange(lfo_index, value) => {
                    let normalized_value = normalize_lfo_range_value(value);
                    if let Some(lfo_index) = LfoIndex::from_i32(lfo_index) {
                        let lfo_values = match lfo_index {
                            LfoIndex::Vibrato => &mut values.vibrato_lfo,
                            LfoIndex::Lfo1 => &mut values.lfo1,
                            LfoIndex::Lfo2 => &mut values.lfo2,
                        };
                        lfo_values.range = normalized_value;
                        set_lfo_values(&ui_weak_thread, lfo_index, lfo_values);
                        set_lfo_range_display(&ui_weak_thread, lfo_index, value);
                    }
                }
                UIUpdates::EnvelopeAttackTime(envelope_index, value) => {
                    if let Some(envelope_index) = EnvelopeIndex::from_i32(envelope_index) {
                        let envelope_values = match envelope_index {
                            EnvelopeIndex::Amp => &mut values.amp_envelope,
                            EnvelopeIndex::Filter => &mut values.filter_envelope,
                            EnvelopeIndex::Envelope1 => &mut values.envelope1,
                            EnvelopeIndex::Envelope2 => &mut values.envelope2,
                        };
                        set_envelope_stage_value(
                            &ui_weak_thread,
                            envelope_index,
                            EnvelopeStage::Attack,
                            envelope_values,
                            value,
                        );
                    }
                }
                UIUpdates::EnvelopeDecayTime(envelope_index, value) => {
                    if let Some(envelope_index) = EnvelopeIndex::from_i32(envelope_index) {
                        let envelope_values = match envelope_index {
                            EnvelopeIndex::Amp => &mut values.amp_envelope,
                            EnvelopeIndex::Filter => &mut values.filter_envelope,
                            EnvelopeIndex::Envelope1 => &mut values.envelope1,
                            EnvelopeIndex::Envelope2 => &mut values.envelope2,
                        };
                        set_envelope_stage_value(
                            &ui_weak_thread,
                            envelope_index,
                            EnvelopeStage::Decay,
                            envelope_values,
                            value,
                        );
                    }
                }
                UIUpdates::EnvelopeSustainLevel(envelope_index, value) => {
                    if let Some(envelope_index) = EnvelopeIndex::from_i32(envelope_index) {
                        let envelope_values = match envelope_index {
                            EnvelopeIndex::Amp => &mut values.amp_envelope,
                            EnvelopeIndex::Filter => &mut values.filter_envelope,
                            EnvelopeIndex::Envelope1 => &mut values.envelope1,
                            EnvelopeIndex::Envelope2 => &mut values.envelope2,
                        };
                        set_envelope_stage_value(
                            &ui_weak_thread,
                            envelope_index,
                            EnvelopeStage::Sustain,
                            envelope_values,
                            value,
                        );
                    }
                }
                UIUpdates::EnvelopeReleaseTime(envelope_index, value) => {
                    if let Some(envelope_index) = EnvelopeIndex::from_i32(envelope_index) {
                        let envelope_values = match envelope_index {
                            EnvelopeIndex::Amp => &mut values.amp_envelope,
                            EnvelopeIndex::Filter => &mut values.filter_envelope,
                            EnvelopeIndex::Envelope1 => &mut values.envelope1,
                            EnvelopeIndex::Envelope2 => &mut values.envelope2,
                        };
                        set_envelope_stage_value(
                            &ui_weak_thread,
                            envelope_index,
                            EnvelopeStage::Release,
                            envelope_values,
                            value,
                        );
                    }
                }
                UIUpdates::EnvelopeInverted(envelope_index, value) => {
                    if let Some(envelope_index) = EnvelopeIndex::from_i32(envelope_index) {
                        let envelope_values = match envelope_index {
                            EnvelopeIndex::Amp => &mut values.amp_envelope,
                            EnvelopeIndex::Filter => &mut values.filter_envelope,
                            EnvelopeIndex::Envelope1 => &mut values.envelope1,
                            EnvelopeIndex::Envelope2 => &mut values.envelope2,
                        };
                        set_envelope_inverted(
                            &ui_weak_thread,
                            envelope_index,
                            envelope_values,
                            value,
                        );
                    }
                }
                UIUpdates::EnvelopeLegato(envelope_index, value) => {
                    if let Some(envelope_index) = EnvelopeIndex::from_i32(envelope_index) {
                        let envelope_values = match envelope_index {
                            EnvelopeIndex::Amp => &mut values.amp_envelope,
                            EnvelopeIndex::Filter => &mut values.filter_envelope,
                            EnvelopeIndex::Envelope1 => &mut values.envelope1,
                            EnvelopeIndex::Envelope2 => &mut values.envelope2,
                        };
                        set_envelope_legato(
                            &ui_weak_thread,
                            envelope_index,
                            envelope_values,
                            value,
                        );
                    }
                }
                UIUpdates::FilterCutoff(value) => {
                    let filter_cutoff_values = &mut values.filter_cutoff;
                    filter_cutoff_values.cutoff =
                        exponential_curve_filter_cutoff_from_normal_value(value);
                    set_filter_cutoff_values(&ui_weak_thread, *filter_cutoff_values);
                }
                UIUpdates::FilterResonance(value) => {
                    let filter_cutoff_values = &mut values.filter_cutoff;
                    filter_cutoff_values.resonance = value;
                    set_filter_cutoff_values(&ui_weak_thread, *filter_cutoff_values);
                }
                UIUpdates::FilterPoles(value) => {
                    let filter_option_values = &mut values.filter_options;
                    filter_option_values.poles =
                        i32::from(normal_value_to_number_of_filter_poles(value));
                    set_filter_options_values(&ui_weak_thread, filter_option_values);
                }
                UIUpdates::FilterKeyTracking(value) => {
                    let filter_option_values = &mut values.filter_options;
                    filter_option_values.key_track = value;
                    set_filter_options_values(&ui_weak_thread, filter_option_values);
                }
                UIUpdates::FilterEnvelopeAmount(value) => {
                    let filter_option_values = &mut values.filter_options;
                    filter_option_values.envelope_amount = value;
                    set_filter_options_values(&ui_weak_thread, filter_option_values);
                }
                UIUpdates::FilterCutOffModAmount(value) => {
                    let filter_option_values = &mut values.filter_options;
                    filter_option_values.cutoff_modulation_amount = value;
                    set_filter_options_values(&ui_weak_thread, filter_option_values);
                }
                UIUpdates::FilterResonanceModAmount(value) => {
                    let filter_option_values = &mut values.filter_options;
                    filter_option_values.resonance_modulation_amount = value;
                    set_filter_options_values(&ui_weak_thread, filter_option_values);
                }

                UIUpdates::OutputMixerBalance(value) => {
                    let output_mixer_values = &mut values.output_mixer;
                    output_mixer_values.balance = value;
                    set_output_mixer_values(&ui_weak_thread, output_mixer_values);
                }

                UIUpdates::OutputMixerLevel(value) => {
                    let output_mixer_values = &mut values.output_mixer;
                    output_mixer_values.level = value;
                    set_output_mixer_values(&ui_weak_thread, output_mixer_values);
                }

                UIUpdates::OutputMixerIsMuted(value) => {
                    let output_mixer_values = &mut values.output_mixer;
                    output_mixer_values.is_muted = normal_value_to_bool(value);
                    set_output_mixer_values(&ui_weak_thread, output_mixer_values);
                }

                UIUpdates::OscillatorMixerBalance(oscillator_index, value) => {
                    let output_mixer_values = &mut values.oscillator_mixer;
                    #[allow(clippy::cast_sign_loss)]
                    // Slint oscillator_index is always non-negative
                    let idx = oscillator_index as usize;
                    output_mixer_values[idx].balance = value;
                    set_oscillator_mixer_values(&ui_weak_thread, output_mixer_values);
                }

                UIUpdates::OscillatorMixerLevel(oscillator_index, value) => {
                    let output_mixer_values = &mut values.oscillator_mixer;
                    #[allow(clippy::cast_sign_loss)]
                    // Slint oscillator_index is always non-negative
                    let idx = oscillator_index as usize;
                    output_mixer_values[idx].level = value;
                    set_oscillator_mixer_values(&ui_weak_thread, output_mixer_values);
                }

                UIUpdates::OscillatorMixerIsMuted(oscillator_index, value) => {
                    let output_mixer_values = &mut values.oscillator_mixer;
                    #[allow(clippy::cast_sign_loss)]
                    // Slint oscillator_index is always non-negative
                    let idx = oscillator_index as usize;
                    output_mixer_values[idx].is_muted = normal_value_to_bool(value);
                    set_oscillator_mixer_values(&ui_weak_thread, output_mixer_values);
                }
                UIUpdates::PortamentoTime(time) => {
                    let global_options_values = &mut values.global_options;
                    global_options_values.portamento_time = time;
                    set_global_options_values(&ui_weak_thread, global_options_values);
                }
                UIUpdates::PortamentoEnabled(is_enabled) => {
                    let global_options_values = &mut values.global_options;
                    global_options_values.portamento_is_enabled = normal_value_to_bool(is_enabled);
                    set_global_options_values(&ui_weak_thread, global_options_values);
                }
                UIUpdates::PitchBendRange(range) => {
                    let global_options_values = &mut values.global_options;
                    // Pitch bend range is bounded to a small value (MINIMUM..=MAXIMUM, e.g. 1–12), well within i32
                    let pitch_bend = u32_to_i32_clamped(normal_value_to_unsigned_integer_range(
                        range,
                        u32::from(Defaults::MIN_PITCH_BEND_RANGE),
                        u32::from(Defaults::MAX_PITCH_BEND_RANGE),
                    ));
                    global_options_values.pitch_bend_range = pitch_bend;
                    set_global_options_values(&ui_weak_thread, global_options_values);
                }
                UIUpdates::VelocityCurve(slope) => {
                    let global_options_values = &mut values.global_options;
                    global_options_values.velocity_curve_slope = slope;
                    set_global_options_values(&ui_weak_thread, global_options_values);
                }
                UIUpdates::HardSync(is_enabled) => {
                    let global_options_values = &mut values.global_options;
                    global_options_values.hard_sync_is_enabled = is_enabled;
                    set_global_options_values(&ui_weak_thread, global_options_values);
                }
                UIUpdates::KeySync(is_enabled) => {
                    let global_options_values = &mut values.global_options;
                    global_options_values.key_sync_is_enabled = is_enabled;
                    set_global_options_values(&ui_weak_thread, global_options_values);
                }
                UIUpdates::SustainPedal(is_enabled) => {
                    let global_options_values = &mut values.global_options;
                    global_options_values.sustain_is_enabled = normal_value_to_bool(is_enabled);
                    set_global_options_values(&ui_weak_thread, global_options_values);
                }
                UIUpdates::ModMatrixRoute(destination_index, source_index) => {
                    let mod_matrix_values = &mut values.mod_matrix;
                    let destination = Destination::from_repr(destination_index).unwrap_or_default();
                    match destination {
                        Destination::FilterCutoff => {
                            mod_matrix_values.filter_cutoff_source_index = source_index;
                        }
                        Destination::VibratoAmount => {
                            mod_matrix_values.vibrato_amount_source_index = source_index;
                        }
                        Destination::OscPitchEG => {
                            mod_matrix_values.osc_pitch_mod_source_index = source_index;
                        }
                        Destination::OscClipperBoost => {
                            mod_matrix_values.osc_clipper_boost_source_index = source_index;
                        }
                        Destination::OscShapeSpecific => {
                            mod_matrix_values.osc_shape_specific_source_index = source_index;
                        }
                        Destination::SampleAndHoldInput => {
                            mod_matrix_values.sample_and_hold_input_source_index = source_index;
                        }
                        Destination::SampleAndHoldClock => {
                            mod_matrix_values.sample_and_hold_clock_source_index = source_index;
                        }
                        Destination::None
                        | Destination::Amplifier
                        | Destination::FilterCutoffEG
                        | Destination::Vibrato
                        | Destination::QuadMixerInputSub
                        | Destination::QuadMixerInputOne
                        | Destination::QuadMixerInputTwo
                        | Destination::QuadMixerInputThree
                        | Destination::PortamentoTime
                        | Destination::FilterResonance => {}
                    }

                    set_mod_matrix_values(&ui_weak_thread, mod_matrix_values);
                }
                UIUpdates::ModMatrixSAndHSpeed(speed) => {
                    let mod_matrix_values = &mut values.mod_matrix;
                    mod_matrix_values.sample_and_hold_speed = speed;

                    set_mod_matrix_values(&ui_weak_thread, mod_matrix_values);
                }
                UIUpdates::Effect(
                    effect_index,
                    is_enabled,
                    parameter1,
                    parameter2,
                    parameter3,
                    parameter4,
                ) => {
                    // effect_index is a Slint UI-sourced index, always non-negative and bounded by array size
                    #[allow(clippy::cast_sign_loss)]
                    let index = effect_index as usize;
                    values.effects[index].is_enabled = is_enabled;
                    values.effects[index].parameters =
                        vec![parameter1, parameter2, parameter3, parameter4];

                    set_effect_values(&ui_weak_thread, &values.effects);
                }
                UIUpdates::Patches(index) => {
                    let unlocked_patches = patches.lock().unwrap_or_else(PoisonError::into_inner);
                    let patch_list = unlocked_patches.patch_list();
                    let user_patch_list = unlocked_patches.user_patch_names();
                    drop(unlocked_patches);

                    let patch_count =
                        i32::try_from(patch_list.all_names().len()).unwrap_or(i32::MAX);
                    if index >= patch_count {
                        log::error!(target: "ui::update_listener", "start_ui_update_listener(): Invalid patch index: {index}");
                        continue;
                    }

                    // index has been validated non-negative and < patch_count above
                    #[allow(clippy::cast_sign_loss)]
                    let patch = match get_module_parameters_from_patch_index(
                        index as usize,
                        &patch_list,
                    ) {
                        Ok(patch) => patch,
                        Err(e) => {
                            log::error!(
                                target: "ui::update_listener",
                                "start_ui_update_listener(): Failed to get preset from index: {e}"
                            );
                            continue;
                        }
                    };

                    let new_values = update_ui_values_from_module_parameters(
                        values.audio_device.clone(),
                        values.midi_port.clone(),
                        &Arc::new(patch),
                        &thread_clock_parameters,
                        Some(index),
                    );

                    *values = new_values;

                    if let Err(e) =
                        push_values_to_ui(&ui_weak_thread, &values, None, user_patch_list)
                    {
                        log::error!(
                            target: "ui::update_listener",
                            "start_ui_update_listener(): Failed to push preset values to UI: {e}"
                        );
                    }
                }
                UIUpdates::PatchList(patch_list) => {
                    set_patch_list(&ui_weak_thread, patch_list);
                }
                UIUpdates::PatchSaveStatus(save_status) => {
                    set_patch_save_status(&ui_weak_thread, save_status);
                }
                UIUpdates::PatchDeleteStatus(save_status) => {
                    set_patch_delete_status(&ui_weak_thread, save_status);
                }
                UIUpdates::UserPatchList(user_patch_list) => {
                    set_user_patch_list(&ui_weak_thread, user_patch_list);
                }
                UIUpdates::PolarityIsFlipped(is_flipped) => {
                    let global_options_values = &mut values.global_options;
                    global_options_values.polarity_is_flipped = is_flipped;
                    set_global_options_values(&ui_weak_thread, global_options_values);
                }
                UIUpdates::ClockSourceIsMidi(is_midi) => {
                    set_clock_source_is_midi(&ui_weak_thread, is_midi);
                }
                UIUpdates::InternalClockBPM(bpm) => {
                    set_internal_clock_bpm(&ui_weak_thread, bpm);
                }
                UIUpdates::SoftClipEnabled(is_enabled) => {
                    let global_options_values = &mut values.global_options;
                    global_options_values.soft_clip_is_enabled = is_enabled;
                    set_global_options_values(&ui_weak_thread, global_options_values);
                }
            }

            drop(values);
        }
    });
}
