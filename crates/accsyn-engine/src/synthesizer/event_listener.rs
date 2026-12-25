use crate::modules::effects::EffectIndex;
use crate::modules::oscillator::WaveShape;
use crate::synthesizer::ModuleParameters;
use crate::synthesizer::clock::{ClockParameters, bpm_from_thirty_second_note_duration};
use crate::synthesizer::constants::{
    ENVELOPE_INDEX_AMP, ENVELOPE_INDEX_ENVELOPE1, ENVELOPE_INDEX_ENVELOPE2, ENVELOPE_INDEX_FILTER,
    LFO_INDEX_LFO1, LFO_INDEX_LFO2, LFO_INDEX_VIBRATO, PATCH_DELETE_FAILURE,
    PATCH_DELETE_FILE_DOES_NOT_EXIST, PATCH_DELETE_SUCCESS, PATCH_SAVE_ALREADY_EXISTS,
    PATCH_SAVE_FAILURE, PATCH_SAVE_SUCCESS,
};
use crate::synthesizer::midi_value_converters::{
    bool_to_normal_value, normal_value_to_signed_integer_range,
};
use crate::synthesizer::patches::{Patches, PatchesError, get_module_parameters_from_patch_index};
use crate::synthesizer::set_parameters::{
    set_effect_is_enabled, set_effect_parameter, set_envelope_amount, set_envelope_attack_time,
    set_envelope_decay_time, set_envelope_inverted, set_envelope_legato, set_envelope_release_time,
    set_envelope_sustain_level, set_envelope_sustain_pedal, set_filter_cutoff,
    set_filter_cutoff_mod_amount, set_filter_poles, set_filter_resonance,
    set_filter_resonance_mod_amount, set_key_tracking_amount, set_lfo_center_value,
    set_lfo_clock_sync, set_lfo_frequency, set_lfo_key_sync, set_lfo_phase, set_lfo_phase_reset,
    set_lfo_range, set_module_parameters_from_preset, set_oscillator_balance,
    set_oscillator_clip_boost, set_oscillator_course_tune, set_oscillator_fine_tune,
    set_oscillator_hard_sync, set_oscillator_key_sync, set_oscillator_level, set_oscillator_mute,
    set_oscillator_pitch_envelope_amount, set_oscillator_polarity, set_oscillator_soft_clip,
    set_output_balance, set_output_level, set_output_mute, set_pitch_bend_range,
    set_portamento_enabled, set_portamento_time, set_velocity_curve,
};
use accsyn_core::casting::i32_to_u8_clamped;
use accsyn_core::defaults::Defaults;
use accsyn_core::synth_events::{
    EnvelopeIndex, LFO_SYNC_INTERVAL_NAMES, LfoIndex, LfoSyncInterval, OscillatorIndex,
    SynthesizerUpdateEvents,
};
use accsyn_core::ui_events::UIUpdates;
use crossbeam_channel::{Receiver, Sender};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Instant;
use strum::EnumCount;

#[allow(clippy::too_many_lines)]
pub fn start_update_event_listener(
    ui_update_receiver: Receiver<SynthesizerUpdateEvents>,
    module_parameters: Arc<ModuleParameters>,
    clock_parameters: Arc<ClockParameters>,
    patches: Arc<Mutex<Patches>>,
    ui_update_sender: Sender<UIUpdates>,
) {
    let mut last_thirty_second_note_time_now: Option<Instant> = None;

    thread::spawn(move || {
        log::debug!(target: "synthesizer::events", "start_update_event_listener(): spawned thread to receive UI events");

        while let Ok(event) = ui_update_receiver.recv() {
            log::trace!(target: "synthesizer::events", "start_update_event_listener(): {event:?}");

            match event {
                SynthesizerUpdateEvents::WaveShapeIndex(oscillator_index, wave_shape_index) => {
                    #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
                    // COUNT is the number of enum variants in WaveShape which is fixed and can't exceed i32::MAX
                    let clamped_wave_shape_index =
                        wave_shape_index.clamp(0, (WaveShape::COUNT - 1) as i32);

                    match usize::try_from(oscillator_index) {
                        Ok(idx) if idx < module_parameters.oscillators.len() => {
                            module_parameters.oscillators[idx]
                                .wave_shape_index
                                .store(i32_to_u8_clamped(wave_shape_index), Relaxed);

                            if let Err(e) = ui_update_sender.send(UIUpdates::OscillatorWaveShape(
                                oscillator_index,
                                clamped_wave_shape_index,
                            )) {
                                log::error!(target: "synthesizer::event_listener", "Failed to send oscillator \
                                Wave Shape Update to the UI: {e}");
                            }

                            let shape_parameter1 = WaveShape::parameter_default_for_index(
                                WaveShape::from_index(i32_to_u8_clamped(clamped_wave_shape_index)),
                            )
                            .0;
                            module_parameters.oscillators[idx]
                                .shape_parameter1
                                .store(shape_parameter1);

                            if let Err(e) = ui_update_sender.send(UIUpdates::OscillatorParameter1(
                                oscillator_index,
                                shape_parameter1,
                            )) {
                                log::error!(target: "synthesizer::event_listener", "Failed to send oscillator \
                                Shape Parameter 1 Update to the UI: {e}");
                            }

                            let shape_parameter2 = WaveShape::parameter_default_for_index(
                                WaveShape::from_index(i32_to_u8_clamped(clamped_wave_shape_index)),
                            )
                            .1;
                            module_parameters.oscillators[idx]
                                .shape_parameter2
                                .store(shape_parameter2);

                            if let Err(e) = ui_update_sender.send(UIUpdates::OscillatorParameter2(
                                oscillator_index,
                                shape_parameter2,
                            )) {
                                log::error!(target: "synthesizer::event_listener", "Failed to send oscillator \
                                Shape Parameter 2 Update to the UI: {e}");
                            }

                            let shape_parameter3 = WaveShape::parameter_default_for_index(
                                WaveShape::from_index(i32_to_u8_clamped(clamped_wave_shape_index)),
                            )
                            .2;
                            module_parameters.oscillators[idx]
                                .shape_parameter3
                                .store(shape_parameter3);

                            if let Err(e) = ui_update_sender.send(UIUpdates::OscillatorParameter3(
                                oscillator_index,
                                shape_parameter3,
                            )) {
                                log::error!(target: "synthesizer::event_listener", "Failed to send oscillator \
                                Shape Parameter 3 Update to the UI: {e}");
                            }
                        }
                        _ => {
                            log::warn!(
                                target: "synthesizer::events",
                                "start_update_event_listener(): Invalid oscillator index: {oscillator_index}"
                            );
                        }
                    }
                }
                SynthesizerUpdateEvents::CourseTune(oscillator_index, course_tune) => {
                    match usize::try_from(oscillator_index) {
                        Ok(idx) if idx < module_parameters.oscillators.len() => {
                            set_oscillator_course_tune(
                                &module_parameters.oscillators[idx],
                                course_tune,
                            );
                        }
                        _ => {
                            log::warn!(
                                target: "synthesizer::events",
                                "start_update_event_listener(): Invalid oscillator index: {oscillator_index}"
                            );
                        }
                    }
                }
                SynthesizerUpdateEvents::FineTune(oscillator_index, fine_tune) => {
                    match usize::try_from(oscillator_index) {
                        Ok(idx) if idx < module_parameters.oscillators.len() => {
                            let cents = set_oscillator_fine_tune(
                                &module_parameters.oscillators[idx],
                                fine_tune,
                            );

                            if let Err(e) =
                                ui_update_sender.send(UIUpdates::OscillatorFineTuneCents(
                                    oscillator_index,
                                    i32::from(cents),
                                ))
                            {
                                log::error!(target: "synthesizer::event_listener", "Failed to send oscillator fine-tune display value to the UI: {e}");
                            }
                        }
                        _ => {
                            log::warn!(
                                target: "synthesizer::events",
                                "start_update_event_listener(): Invalid oscillator index: {oscillator_index}"
                            );
                        }
                    }
                }
                SynthesizerUpdateEvents::ClipperBoost(oscillator_index, boost) => {
                    match usize::try_from(oscillator_index) {
                        Ok(index) if index < module_parameters.oscillators.len() => {
                            set_oscillator_clip_boost(&module_parameters.oscillators[index], boost);

                            if let Err(e) = ui_update_sender
                                .send(UIUpdates::OscillatorClipperBoost(oscillator_index, boost))
                            {
                                log::error!(target: "synthesizer::event_listener", "Failed to send oscillator clipper boost display value to the UI: {e}");
                            }
                        }
                        _ => {
                            log::warn!(

                                target: "synthesizer::events",
                                "start_update_event_listener(): Invalid oscillator index: {oscillator_index}"
                            );
                        }
                    }
                }
                SynthesizerUpdateEvents::PitchEnvelopeAmount(oscillator_index, amount) => {
                    match usize::try_from(oscillator_index) {
                        Ok(index) if index < module_parameters.oscillators.len() => {
                            set_oscillator_pitch_envelope_amount(
                                &module_parameters.oscillators[index],
                                amount,
                            );
                        }
                        _ => {
                            log::warn!(
                                target: "synthesizer::events",
                                "start_update_event_listener(): Invalid oscillator index: {oscillator_index}"
                            );
                        }
                    }
                }
                SynthesizerUpdateEvents::Parameter1(oscillator_index, parameter) => {
                    match usize::try_from(oscillator_index) {
                        Ok(idx) if idx < module_parameters.oscillators.len() => {
                            module_parameters.oscillators[idx]
                                .shape_parameter1
                                .store(parameter);

                            if let Err(e) = ui_update_sender
                                .send(UIUpdates::OscillatorParameter1(oscillator_index, parameter))
                            {
                                log::error!(target: "synthesizer::event_listener", "Failed to send oscillator shape \
                                parameter 1 display value to the UI: {e}");
                            }
                        }
                        _ => {
                            log::warn!(
                                target: "synthesizer::events",
                                "start_update_event_listener(): Invalid oscillator index: {oscillator_index}"
                            );
                        }
                    }
                }
                SynthesizerUpdateEvents::Parameter2(oscillator_index, parameter) => {
                    match usize::try_from(oscillator_index) {
                        Ok(idx) if idx < module_parameters.oscillators.len() => {
                            module_parameters.oscillators[idx]
                                .shape_parameter2
                                .store(parameter);

                            if let Err(e) = ui_update_sender
                                .send(UIUpdates::OscillatorParameter2(oscillator_index, parameter))
                            {
                                log::error!(target: "synthesizer::event_listener", "Failed to send oscillator shape \
                                parameter 2 display value to the UI: {e}");
                            }
                        }
                        _ => {
                            log::warn!(
                                target: "synthesizer::events",
                                "start_update_event_listener(): Invalid oscillator index: {oscillator_index}"
                            );
                        }
                    }
                }
                SynthesizerUpdateEvents::Parameter3(oscillator_index, parameter) => {
                    match usize::try_from(oscillator_index) {
                        Ok(idx) if idx < module_parameters.oscillators.len() => {
                            module_parameters.oscillators[idx]
                                .shape_parameter3
                                .store(parameter);

                            if let Err(e) = ui_update_sender
                                .send(UIUpdates::OscillatorParameter3(oscillator_index, parameter))
                            {
                                log::error!(target: "synthesizer::event_listener", "Failed to send oscillator shape \
                                parameter 3 display value to the UI: {e}");
                            }
                        }
                        _ => {
                            log::warn!(
                                target: "synthesizer::events",
                                "start_update_event_listener(): Invalid oscillator index: {oscillator_index}"
                            );
                        }
                    }
                }
                SynthesizerUpdateEvents::FilterCutoffFrequency(frequency) => {
                    set_filter_cutoff(&module_parameters.filter, frequency);
                }
                SynthesizerUpdateEvents::FilterResonance(resonance) => {
                    set_filter_resonance(&module_parameters.filter, resonance);
                }
                SynthesizerUpdateEvents::FilterPoleCount(poles) => {
                    set_filter_poles(&module_parameters.filter, poles);

                    if let Err(e) = ui_update_sender.send(UIUpdates::FilterPoles(poles)) {
                        log::error!(target: "synthesizer::event_listener", "Failed to send filter poles \
                        display value to the UI: {e}");
                    }
                }
                SynthesizerUpdateEvents::FilterKeyTrackingAmount(amount) => {
                    set_key_tracking_amount(&module_parameters.filter, amount);

                    if let Err(e) = ui_update_sender.send(UIUpdates::FilterKeyTracking(amount)) {
                        log::error!(target: "synthesizer::event_listener", "Failed to send filter key-tracking \
                        display value to the UI: {e}");
                    }
                }
                SynthesizerUpdateEvents::FilterEnvelopeAmount(amount) => {
                    set_envelope_amount(
                        &module_parameters.envelopes[EnvelopeIndex::Filter as usize],
                        amount,
                    );

                    if let Err(e) = ui_update_sender.send(UIUpdates::FilterEnvelopeAmount(amount)) {
                        log::error!(target: "synthesizer::event_listener", "Failed to send filter envelope amount \
                        display value to the UI: {e}");
                    }
                }
                SynthesizerUpdateEvents::FilterCutOffModAmount(amount) => {
                    set_filter_cutoff_mod_amount(&module_parameters.filter, amount);

                    if let Err(e) = ui_update_sender.send(UIUpdates::FilterCutOffModAmount(amount))
                    {
                        log::error!(target: "synthesizer::event_listener", "Failed to send filter cutOff mod amount \
                        display value to the UI: {e}");
                    }
                }
                SynthesizerUpdateEvents::FilterResonanceModAmount(amount) => {
                    set_filter_resonance_mod_amount(&module_parameters.filter, amount);

                    if let Err(e) =
                        ui_update_sender.send(UIUpdates::FilterResonanceModAmount(amount))
                    {
                        log::error!(target: "synthesizer::event_listener", "Failed to send filter resonance mod amount \
                        display value to the UI: {e}");
                    }
                }
                SynthesizerUpdateEvents::FilterEnvelopeAttack(envelope_index, milliseconds) => {
                    match envelope_index {
                        ENVELOPE_INDEX_AMP => {
                            set_envelope_attack_time(
                                &module_parameters.envelopes[EnvelopeIndex::Amp as usize],
                                milliseconds,
                            );
                        }
                        ENVELOPE_INDEX_FILTER => set_envelope_attack_time(
                            &module_parameters.envelopes[EnvelopeIndex::Filter as usize],
                            milliseconds,
                        ),
                        ENVELOPE_INDEX_ENVELOPE1 => set_envelope_attack_time(
                            &module_parameters.envelopes[EnvelopeIndex::Envelope1 as usize],
                            milliseconds,
                        ),
                        ENVELOPE_INDEX_ENVELOPE2 => set_envelope_attack_time(
                            &module_parameters.envelopes[EnvelopeIndex::Envelope2 as usize],
                            milliseconds,
                        ),
                        _ => {
                            log::warn!(
                                target: "synthesizer::events",
                                "start_ui_event_listener():SynthesizerUpdateEvents::FilterEnvelopeAttack: Invalid \
                                Envelope index: {envelope_index}"
                            );
                        }
                    }
                }
                SynthesizerUpdateEvents::FilterEnvelopeDecay(envelope_index, milliseconds) => {
                    match envelope_index {
                        ENVELOPE_INDEX_AMP => {
                            set_envelope_decay_time(
                                &module_parameters.envelopes[EnvelopeIndex::Amp as usize],
                                milliseconds,
                            );
                        }
                        ENVELOPE_INDEX_FILTER => set_envelope_decay_time(
                            &module_parameters.envelopes[EnvelopeIndex::Filter as usize],
                            milliseconds,
                        ),
                        ENVELOPE_INDEX_ENVELOPE1 => set_envelope_decay_time(
                            &module_parameters.envelopes[EnvelopeIndex::Envelope1 as usize],
                            milliseconds,
                        ),
                        ENVELOPE_INDEX_ENVELOPE2 => set_envelope_decay_time(
                            &module_parameters.envelopes[EnvelopeIndex::Envelope2 as usize],
                            milliseconds,
                        ),
                        _ => {
                            log::warn!(
                                target: "synthesizer::events",
                                "start_ui_event_listener():SynthesizerUpdateEvents::FilterEnvelopeDecay: Invalid \
                                Envelope index: {envelope_index}"
                            );
                        }
                    }
                }
                SynthesizerUpdateEvents::FilterEnvelopeSustain(envelope_index, level) => {
                    match envelope_index {
                        ENVELOPE_INDEX_AMP => {
                            set_envelope_sustain_level(
                                &module_parameters.envelopes[EnvelopeIndex::Amp as usize],
                                level,
                            );
                        }
                        ENVELOPE_INDEX_FILTER => {
                            set_envelope_sustain_level(
                                &module_parameters.envelopes[EnvelopeIndex::Filter as usize],
                                level,
                            );
                        }
                        ENVELOPE_INDEX_ENVELOPE1 => set_envelope_sustain_level(
                            &module_parameters.envelopes[EnvelopeIndex::Envelope1 as usize],
                            level,
                        ),
                        ENVELOPE_INDEX_ENVELOPE2 => set_envelope_sustain_level(
                            &module_parameters.envelopes[EnvelopeIndex::Envelope2 as usize],
                            level,
                        ),
                        _ => {
                            log::warn!(
                                target: "synthesizer::events",
                                "start_ui_event_listener():SynthesizerUpdateEvents::FilterEnvelopeSustain: Invalid \
                                Envelope index: {envelope_index}"
                            );
                        }
                    }
                }
                SynthesizerUpdateEvents::FilterEnvelopeRelease(envelope_index, milliseconds) => {
                    match envelope_index {
                        ENVELOPE_INDEX_AMP => {
                            set_envelope_release_time(
                                &module_parameters.envelopes[EnvelopeIndex::Amp as usize],
                                milliseconds,
                            );
                        }
                        ENVELOPE_INDEX_FILTER => set_envelope_release_time(
                            &module_parameters.envelopes[EnvelopeIndex::Filter as usize],
                            milliseconds,
                        ),
                        ENVELOPE_INDEX_ENVELOPE1 => set_envelope_release_time(
                            &module_parameters.envelopes[EnvelopeIndex::Envelope1 as usize],
                            milliseconds,
                        ),
                        ENVELOPE_INDEX_ENVELOPE2 => set_envelope_release_time(
                            &module_parameters.envelopes[EnvelopeIndex::Envelope2 as usize],
                            milliseconds,
                        ),
                        _ => {
                            log::warn!(
                                target: "synthesizer::events",
                                "start_ui_event_listener():SynthesizerUpdateEvents::FilterEnvelopeRelease: Invalid \
                                Envelope index: {envelope_index}"
                            );
                        }
                    }
                }
                SynthesizerUpdateEvents::FilterEnvelopeInvert(envelope_index, is_inverted) => {
                    match envelope_index {
                        ENVELOPE_INDEX_AMP => set_envelope_inverted(
                            &module_parameters.envelopes[EnvelopeIndex::Amp as usize],
                            f32::from(is_inverted),
                        ),
                        ENVELOPE_INDEX_FILTER => set_envelope_inverted(
                            &module_parameters.envelopes[EnvelopeIndex::Filter as usize],
                            f32::from(is_inverted),
                        ),
                        ENVELOPE_INDEX_ENVELOPE1 => set_envelope_inverted(
                            &module_parameters.envelopes[EnvelopeIndex::Envelope1 as usize],
                            f32::from(is_inverted),
                        ),
                        ENVELOPE_INDEX_ENVELOPE2 => set_envelope_inverted(
                            &module_parameters.envelopes[EnvelopeIndex::Envelope2 as usize],
                            f32::from(is_inverted),
                        ),
                        _ => {
                            log::warn!(
                                target: "synthesizer::events",
                                "start_ui_event_listener():SynthesizerUpdateEvents::FilterEnvelopeInvert: Invalid \
                                Envelope index: {envelope_index}"
                            );
                        }
                    }
                }
                SynthesizerUpdateEvents::FilterEnvelopeLegato(envelope_index, is_enabled) => {
                    match envelope_index {
                        ENVELOPE_INDEX_AMP => set_envelope_legato(
                            &module_parameters.envelopes[EnvelopeIndex::Amp as usize],
                            f32::from(is_enabled),
                        ),
                        ENVELOPE_INDEX_FILTER => set_envelope_legato(
                            &module_parameters.envelopes[EnvelopeIndex::Filter as usize],
                            f32::from(is_enabled),
                        ),
                        ENVELOPE_INDEX_ENVELOPE1 => set_envelope_legato(
                            &module_parameters.envelopes[EnvelopeIndex::Envelope1 as usize],
                            f32::from(is_enabled),
                        ),
                        ENVELOPE_INDEX_ENVELOPE2 => set_envelope_legato(
                            &module_parameters.envelopes[EnvelopeIndex::Envelope2 as usize],
                            f32::from(is_enabled),
                        ),
                        _ => {
                            log::warn!(
                                target: "synthesizer::events",
                                "start_ui_event_listener():SynthesizerUpdateEvents::FilterEnvelopeLegato: Invalid \
                                Envelope index: {envelope_index}"
                            );
                        }
                    }
                }
                SynthesizerUpdateEvents::LfoFrequency(lfo_index, normal_value) => {
                    if LfoIndex::from_i32(lfo_index).is_none() {
                        log::warn!(
                            target: "synthesizer::events",
                            "start_ui_event_listener():SynthesizerUpdateEvents::LfoFrequency: Invalid LFO index: {lfo_index}"
                        );
                        continue;
                    }

                    let lfo_sync_interval_index = LfoSyncInterval::from_normal_value(normal_value);
                    let lfo_sync_interval =
                        LFO_SYNC_INTERVAL_NAMES[lfo_sync_interval_index as usize];

                    if let Err(e) = ui_update_sender.send(UIUpdates::LFOClockSyncIntervalDisplay(
                        lfo_index,
                        lfo_sync_interval.to_string(),
                    )) {
                        log::error!(target: "synthesizer::event_listener", "Failed to send LFO clock sync interval \
                            display value to the UI: {e}");
                    }

                    module_parameters.lfos[lfo_index.unsigned_abs() as usize]
                        .thirty_second_notes
                        .store(lfo_sync_interval_index.to_thirty_second_notes(), Relaxed);

                    let bpm = clock_parameters.bpm_from_current_source();
                    module_parameters.lfos[lfo_index.unsigned_abs() as usize]
                        .set_synced_frequency_from_bpm(bpm);

                    let display_frequency = set_lfo_frequency(
                        &module_parameters.lfos[lfo_index.unsigned_abs() as usize],
                        normal_value,
                    );

                    if let Err(e) = ui_update_sender
                        .send(UIUpdates::LFOFrequencyDisplay(lfo_index, display_frequency))
                    {
                        log::error!(target: "synthesizer::event_listener", "Failed to send LFO frequency display value to the UI: {e}");
                    }
                }
                SynthesizerUpdateEvents::LfoShapeIndex(lfo_index, wave_shape_index) => {
                    match lfo_index {
                        LFO_INDEX_VIBRATO => {
                            module_parameters.lfos[LfoIndex::Vibrato as usize]
                                .wave_shape
                                .store(i32_to_u8_clamped(wave_shape_index), Relaxed);
                        }
                        LFO_INDEX_LFO1 => {
                            module_parameters.lfos[LfoIndex::Lfo1 as usize]
                                .wave_shape
                                .store(i32_to_u8_clamped(wave_shape_index), Relaxed);
                        }
                        LFO_INDEX_LFO2 => {
                            module_parameters.lfos[LfoIndex::Lfo2 as usize]
                                .wave_shape
                                .store(i32_to_u8_clamped(wave_shape_index), Relaxed);
                        }
                        _ => {
                            log::warn!(
                                target: "synthesizer::events",
                                "start_ui_event_listener():SynthesizerUpdateEvents::LfoShapeIndex: Invalid\
                                 LFO index: {lfo_index}"
                            );
                        }
                    }
                }
                SynthesizerUpdateEvents::LfoPhase(lfo_index, phase) => {
                    match lfo_index {
                        LFO_INDEX_VIBRATO => {
                            set_lfo_phase(
                                &module_parameters.lfos[LfoIndex::Vibrato as usize],
                                phase,
                            );
                        }
                        LFO_INDEX_LFO1 => {
                            set_lfo_phase(&module_parameters.lfos[LfoIndex::Lfo1 as usize], phase);
                        }
                        LFO_INDEX_LFO2 => {
                            set_lfo_phase(&module_parameters.lfos[LfoIndex::Lfo2 as usize], phase);
                        }
                        _ => {
                            log::warn!(
                                target: "synthesizer::events",
                                "start_ui_event_listener():SynthesizerUpdateEvents::LfoPhase: Invalid LFO index: {lfo_index}"
                            );
                        }
                    }
                    if let Err(e) = ui_update_sender.send(UIUpdates::LFOPhase(lfo_index, phase)) {
                        log::error!(target: "synthesizer::event_listener", "Failed to send LFO phase to the UI: {e}");
                    }
                }
                SynthesizerUpdateEvents::LfoPhaseReset(lfo_index) => {
                    match lfo_index {
                        LFO_INDEX_VIBRATO => {
                            set_lfo_phase_reset(
                                &module_parameters.lfos[LfoIndex::Vibrato as usize],
                            );
                        }
                        LFO_INDEX_LFO1 => {
                            set_lfo_phase_reset(&module_parameters.lfos[LfoIndex::Lfo1 as usize]);
                        }
                        LFO_INDEX_LFO2 => {
                            set_lfo_phase_reset(&module_parameters.lfos[LfoIndex::Lfo2 as usize]);
                        }
                        _ => {
                            log::warn!(
                                target: "synthesizer::events",
                                "start_ui_event_listener():SynthesizerUpdateEvents::LfoPhaseReset: Invalid LFO index: {lfo_index}"
                            );
                        }
                    }
                    if let Err(e) =
                        ui_update_sender.send(UIUpdates::LFOPhase(lfo_index, Defaults::LFO_PHASE))
                    {
                        log::error!(target: "synthesizer::event_listener", "Failed to send LFO phase reset to the UI: {e}");
                    }
                }
                SynthesizerUpdateEvents::LfoClockSyncEnabled(lfo_index, is_enabled) => {
                    match lfo_index {
                        LFO_INDEX_VIBRATO => {
                            set_lfo_clock_sync(
                                &module_parameters.lfos[LfoIndex::Vibrato as usize],
                                is_enabled,
                            );
                        }
                        LFO_INDEX_LFO1 => {
                            set_lfo_clock_sync(
                                &module_parameters.lfos[LfoIndex::Lfo1 as usize],
                                is_enabled,
                            );
                        }
                        LFO_INDEX_LFO2 => {
                            set_lfo_clock_sync(
                                &module_parameters.lfos[LfoIndex::Lfo2 as usize],
                                is_enabled,
                            );
                        }
                        _ => {
                            log::warn!(
                                target: "synthesizer::events",
                                "start_ui_event_listener():SynthesizerUpdateEvents::LfoClockSyncEnabled: Invalid LFO index: \
                                {lfo_index}"
                            );
                        }
                    }
                }
                SynthesizerUpdateEvents::LfoKeySyncEnabled(lfo_index, is_enabled) => {
                    match lfo_index {
                        LFO_INDEX_VIBRATO => {
                            set_lfo_key_sync(
                                &module_parameters.lfos[LfoIndex::Vibrato as usize],
                                is_enabled,
                            );
                        }
                        LFO_INDEX_LFO1 => {
                            set_lfo_key_sync(
                                &module_parameters.lfos[LfoIndex::Lfo1 as usize],
                                is_enabled,
                            );
                        }
                        LFO_INDEX_LFO2 => {
                            set_lfo_key_sync(
                                &module_parameters.lfos[LfoIndex::Lfo2 as usize],
                                is_enabled,
                            );
                        }
                        _ => {
                            log::warn!(
                                target: "synthesizer::events",
                                "start_ui_event_listener():SynthesizerUpdateEvents::LfoKeySyncEnabled: Invalid LFO index: \
                                {lfo_index}"
                            );
                        }
                    }
                }
                SynthesizerUpdateEvents::LfoCenterValue(lfo_index, normalized_value) => {
                    let center_value = match lfo_index {
                        LFO_INDEX_VIBRATO => set_lfo_center_value(
                            &module_parameters.lfos[LfoIndex::Vibrato as usize],
                            normalized_value,
                        ),
                        LFO_INDEX_LFO1 => set_lfo_center_value(
                            &module_parameters.lfos[LfoIndex::Lfo1 as usize],
                            normalized_value,
                        ),
                        LFO_INDEX_LFO2 => set_lfo_center_value(
                            &module_parameters.lfos[LfoIndex::Lfo2 as usize],
                            normalized_value,
                        ),
                        _ => {
                            log::warn!(
                                target: "synthesizer::events",
                                "start_ui_event_listener():SynthesizerUpdateEvents::LfoCenterValue: Invalid LFO index: \
                                {lfo_index}"
                            );
                            continue;
                        }
                    };

                    if let Err(e) =
                        ui_update_sender.send(UIUpdates::LFOCenterValue(lfo_index, center_value))
                    {
                        log::error!(target: "synthesizer::event_listener", "Failed to send the LFO center value \
                        display value to the UI: {e}");
                    }
                }
                SynthesizerUpdateEvents::LfoRange(lfo_index, nomalized_value) => {
                    let range = match lfo_index {
                        LFO_INDEX_VIBRATO => set_lfo_range(
                            &module_parameters.lfos[LfoIndex::Vibrato as usize],
                            nomalized_value,
                        ),
                        LFO_INDEX_LFO1 => set_lfo_range(
                            &module_parameters.lfos[LfoIndex::Lfo1 as usize],
                            nomalized_value,
                        ),
                        LFO_INDEX_LFO2 => set_lfo_range(
                            &module_parameters.lfos[LfoIndex::Lfo2 as usize],
                            nomalized_value,
                        ),
                        _ => {
                            log::warn!(
                                target: "synthesizer::events",
                                "start_ui_event_listener():SynthesizerUpdateEvents::LfoRange: Invalid LFO index: \
                                {lfo_index}"
                            );
                            continue;
                        }
                    };

                    if let Err(e) = ui_update_sender.send(UIUpdates::LFORange(lfo_index, range)) {
                        log::error!(target: "synthesizer::event_listener", "Failed to send the LFO range \
                        display value to the UI: {e}");
                    }
                }
                SynthesizerUpdateEvents::PortamentoEnabled(is_enabled) => {
                    set_portamento_enabled(&module_parameters.oscillators, f32::from(is_enabled));
                }
                SynthesizerUpdateEvents::PortamentoTime(milliseconds) => {
                    set_portamento_time(&module_parameters.oscillators, milliseconds);
                }
                SynthesizerUpdateEvents::PitchBendRange(range) => {
                    set_pitch_bend_range(&module_parameters.keyboard, range);
                }
                SynthesizerUpdateEvents::VelocityCurve(curve) => {
                    set_velocity_curve(&module_parameters.keyboard, curve);
                }
                SynthesizerUpdateEvents::SustainPedal(is_enabled) => {
                    set_envelope_sustain_pedal(
                        &module_parameters.envelopes,
                        bool_to_normal_value(is_enabled),
                    );
                }
                SynthesizerUpdateEvents::HardSyncEnabled(is_enabled) => {
                    set_oscillator_hard_sync(&module_parameters.oscillators, is_enabled);
                }
                SynthesizerUpdateEvents::KeySyncEnabled(is_enabled) => {
                    set_oscillator_key_sync(&module_parameters.oscillators, is_enabled);
                }
                SynthesizerUpdateEvents::PolarityFlipped(is_flipped) => {
                    set_oscillator_polarity(&module_parameters.keyboard, is_flipped);

                    if let Err(e) = ui_update_sender.send(UIUpdates::PolarityIsFlipped(is_flipped))
                    {
                        log::error!(target: "synthesizer::event_listener", "Failed to send the polarity state update \
                        to the UI: {is_flipped} - {e}");
                    }
                }
                SynthesizerUpdateEvents::SoftClipEnabled(is_enabled) => {
                    set_oscillator_soft_clip(&module_parameters.mixer, is_enabled);

                    if let Err(e) = ui_update_sender.send(UIUpdates::SoftClipEnabled(is_enabled)) {
                        log::error!(target: "synthesizer::event_listener", "Failed to send the output soft clipping \
                        state update to the UI: is enabled == {is_enabled} - {e}");
                    }
                }
                SynthesizerUpdateEvents::OutputBalance(balance) => {
                    set_output_balance(&module_parameters.mixer, balance);
                }
                SynthesizerUpdateEvents::OutputLevel(level) => {
                    set_output_level(&module_parameters.mixer, level);
                }
                SynthesizerUpdateEvents::OutputMute(is_muted) => {
                    set_output_mute(&module_parameters.mixer, f32::from(is_muted));
                }
                SynthesizerUpdateEvents::OscillatorMixerBalance(oscillator_index, balance) => {
                    if let Some(oscillator) = OscillatorIndex::from_i32(oscillator_index) {
                        set_oscillator_balance(&module_parameters.mixer, oscillator, balance);
                    } else {
                        log::warn!(
                            target: "synthesizer::events",
                            "start_ui_event_listener():SynthesizerUpdateEvents::OscillatorMixerBalance: Invalid oscillator index: {oscillator_index}"
                        );
                    }
                }
                SynthesizerUpdateEvents::OscillatorMixerLevel(oscillator_index, level) => {
                    if let Some(oscillator) = OscillatorIndex::from_i32(oscillator_index) {
                        set_oscillator_level(&module_parameters.mixer, oscillator, level);
                    } else {
                        log::warn!(
                            target: "synthesizer::events",
                            "start_ui_event_listener():SynthesizerUpdateEvents::OscillatorMixerLevel: Invalid oscillator index: {oscillator_index}"
                        );
                    }
                }
                SynthesizerUpdateEvents::OscillatorMixerMute(oscillator_index, is_muted) => {
                    if let Some(oscillator) = OscillatorIndex::from_i32(oscillator_index) {
                        set_oscillator_mute(
                            &module_parameters.mixer,
                            oscillator,
                            f32::from(is_muted),
                        );
                    } else {
                        log::warn!(
                            target: "synthesizer::events",
                            "start_ui_event_listener():SynthesizerUpdateEvents::OscillatorMixerMute: Invalid oscillator index: {oscillator_index}"
                        );
                    }
                }
                SynthesizerUpdateEvents::EffectEnabled(effect_index, is_enabled) => {
                    if let Some(effect) = EffectIndex::from_i32(effect_index) {
                        set_effect_is_enabled(&module_parameters.effects, effect, is_enabled);

                        if let Err(e) = ui_update_sender.send(UIUpdates::Effect(
                            effect_index,
                            is_enabled,
                            module_parameters.effects[effect as usize].parameters[0].load(),
                            module_parameters.effects[effect as usize].parameters[1].load(),
                            module_parameters.effects[effect as usize].parameters[2].load(),
                            module_parameters.effects[effect as usize].parameters[3].load(),
                        )) {
                            log::error!(target: "synthesizer::event_listener", "Failed to send effect enabled state \
                             display value to the UI: {e}");
                        }
                    } else {
                        log::warn!(
                            target: "synthesizer::events",
                            "start_ui_event_listener():SynthesizerUpdateEvents::EffectEnabled: Invalid effect index: \
                            {effect_index}"
                        );
                    }
                }
                SynthesizerUpdateEvents::EffectParameterValues(
                    effect_index,
                    parameter_index,
                    value,
                ) => {
                    if let Some(effect) = EffectIndex::from_i32(effect_index) {
                        set_effect_parameter(
                            &module_parameters.effects,
                            effect,
                            parameter_index,
                            value,
                        );
                    } else {
                        log::warn!(
                            target: "synthesizer::events",
                            "start_ui_event_listener():SynthesizerUpdateEvents::EffectEnabled: Invalid effect index: \
                            {effect_index}"
                        );
                    }
                }
                SynthesizerUpdateEvents::PatchChanged(preset_index) => {
                    let patch_list = patches
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .patch_list();

                    let Some(preset_idx) = usize::try_from(preset_index)
                        .ok()
                        .filter(|&idx| idx < patch_list.all_names().len())
                    else {
                        log::warn!(target: "synthesizer::event_listener", "Invalid preset index: {preset_index}");
                        continue;
                    };

                    let patch = match get_module_parameters_from_patch_index(
                        preset_idx,
                        &patch_list,
                    ) {
                        Ok(preset) => preset,
                        Err(e) => {
                            log::error!(target: "synthesizer::event_listener", "Failed to get preset from index {preset_index}: {e}");
                            continue;
                        }
                    };

                    set_module_parameters_from_preset(&module_parameters, &patch);
                    log::info!(target: "synthesizer::event_listener", "Preset changed to index {preset_index}");
                }
                SynthesizerUpdateEvents::PatchSaved(patch_name) => {
                    let mut thread_patches = patches.lock().unwrap_or_else(PoisonError::into_inner);

                    let save_status = match thread_patches
                        .save_patch(&patch_name, &module_parameters)
                    {
                        Ok(()) => {
                            log::info!(target: "synthesizer::event_listener", "Saved patch: {patch_name}");
                            (true, PATCH_SAVE_SUCCESS.to_string())
                        }
                        Err(err) => {
                            if err == PatchesError::FileAlreadyExists {
                                log::error!(target: "synthesizer::event_listener", "Patch name already exists: {patch_name}: {err}");
                                (false, PATCH_SAVE_ALREADY_EXISTS.to_string())
                            } else {
                                log::error!(target: "synthesizer::event_listener", "Could not save patch: {patch_name}: {err}");
                                (false, PATCH_SAVE_FAILURE.to_string())
                            }
                        }
                    };

                    if let Err(e) =
                        ui_update_sender.send(UIUpdates::PatchSaveStatus(save_status.clone()))
                    {
                        log::error!(target: "synthesizer::event_listener", "Failed to send patch save status to the UI: {e}");
                        continue;
                    }

                    if save_status.0 {
                        let patch_list = thread_patches.patch_list().all_names();

                        if let Err(e) = ui_update_sender.send(UIUpdates::PatchList(patch_list)) {
                            log::error!(target: "synthesizer::event_listener", "Failed to send new patch list to the UI: {e}");
                        }

                        let user_patch_list = thread_patches.user_patch_names();
                        if let Err(e) =
                            ui_update_sender.send(UIUpdates::UserPatchList(user_patch_list))
                        {
                            log::error!(target: "synthesizer::event_listener", "Failed to send new patch list to the UI: {e}");
                        }
                    }
                }
                SynthesizerUpdateEvents::PatchDeleted(patch_name) => {
                    let mut thread_patches = patches.lock().unwrap_or_else(PoisonError::into_inner);

                    let delete_status = match thread_patches
                        .delete_patch_by_name(patch_name.clone())
                    {
                        Ok(()) => {
                            log::info!(target: "synthesizer::event_listener", "Deleted patch: {patch_name}");
                            (true, PATCH_DELETE_SUCCESS.to_string())
                        }
                        Err(err)
                            if err == PatchesError::PatchNameDoesNotExist(patch_name.clone()) =>
                        {
                            log::warn!(target: "synthesizer::event_listener", "Patch file at {patch_name} does not exist");
                            (false, PATCH_DELETE_FILE_DOES_NOT_EXIST.to_string())
                        }
                        Err(err) => {
                            log::warn!(target: "synthesizer::event_listener", "Could not delete patch: {patch_name} -\
                            {err}");
                            (false, PATCH_DELETE_FAILURE.to_string())
                        }
                    };

                    if let Err(e) =
                        ui_update_sender.send(UIUpdates::PatchDeleteStatus(delete_status.clone()))
                    {
                        log::error!(target: "synthesizer::event_listener", "Failed to send patch save status to the UI: {e}");
                        continue;
                    }

                    let patch_list = thread_patches.patch_list().all_names();
                    if let Err(e) = ui_update_sender.send(UIUpdates::PatchList(patch_list)) {
                        log::error!(target: "synthesizer::event_listener", "Failed to send new patch list to the UI: {e}");
                    }

                    let user_patch_list = thread_patches.user_patch_names();
                    if let Err(e) = ui_update_sender.send(UIUpdates::UserPatchList(user_patch_list))
                    {
                        log::error!(target: "synthesizer::event_listener", "Failed to send new patch list to the UI: {e}");
                    }
                }
                SynthesizerUpdateEvents::ClockSourceMidi(is_midi) => {
                    clock_parameters.source_is_midi.store(is_midi, Relaxed);

                    if let Err(e) = ui_update_sender.send(UIUpdates::ClockSourceIsMidi(is_midi)) {
                        log::error!(target: "synthesizer::event_listener", "Failed to send the clock source state \
                        update to the UI: is_midi == {is_midi} - {e}");
                    }

                    let bpm = clock_parameters.bpm_from_current_source();

                    module_parameters
                        .lfos
                        .iter()
                        .filter(|lfo| lfo.clock_synced.load(Relaxed))
                        .for_each(|lfo| {
                            // Clamped to positive values < u16::MAX before casting
                            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                            lfo.set_synced_frequency_from_bpm(bpm);
                        });
                }
                SynthesizerUpdateEvents::InternalClockBPM(normal_value) => {
                    let new_bpm = normal_value_to_signed_integer_range(
                        normal_value,
                        i32::from(Defaults::MIN_BEATS_PER_MINUTE),
                        i32::from(Defaults::MAX_BEATS_PER_MINUTE),
                    );

                    // Clamped to positive values < u16::MAX before casting
                    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                    clock_parameters.internal_bpm.store(new_bpm as u16, Relaxed);

                    if let Err(e) = ui_update_sender.send(UIUpdates::InternalClockBPM(new_bpm)) {
                        log::error!(target: "synthesizer::event_listener", "Failed to send internal \
                            clock bpm update to the UI: {e}");
                    }

                    if clock_parameters.source_is_midi.load(Relaxed) {
                        continue;
                    }

                    if let Err(e) = ui_update_sender.send(UIUpdates::ClockBPM(new_bpm)) {
                        log::error!(target: "synthesizer::event_listener", "Failed to send midi \
                            clock display bpm update to the UI: {e}");
                    }

                    module_parameters
                        .lfos
                        .iter()
                        .filter(|lfo| lfo.clock_synced.load(Relaxed))
                        .for_each(|lfo| {
                            // Clamped to positive values < u16::MAX before casting
                            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                            lfo.set_synced_frequency_from_bpm(new_bpm as u16);
                        });
                }
                SynthesizerUpdateEvents::MidiThirtySecondNote => {
                    if !clock_parameters.source_is_midi.load(Relaxed) {
                        continue;
                    }

                    let Some(last_thirty_second_note) = last_thirty_second_note_time_now else {
                        last_thirty_second_note_time_now = Some(Instant::now());
                        continue;
                    };

                    let current_note_time = Instant::now();
                    last_thirty_second_note_time_now = Some(current_note_time);
                    let thirty_second_note_duration = current_note_time - last_thirty_second_note;

                    let new_bpm = bpm_from_thirty_second_note_duration(thirty_second_note_duration);
                    clock_parameters.midi_bpm.store(new_bpm, Relaxed);

                    if let Err(e) = ui_update_sender.send(UIUpdates::ClockBPM(i32::from(new_bpm))) {
                        log::error!(target: "synthesizer::event_listener", "Failed to send midi \
                            clock bpm update to the UI: {e}");
                    }

                    module_parameters
                        .lfos
                        .iter()
                        .filter(|lfo| lfo.clock_synced.load(Relaxed))
                        .for_each(|lfo| {
                            lfo.set_synced_frequency_from_bpm(new_bpm);
                            lfo.sync_triggered.store(true, Relaxed);
                        });
                }
                SynthesizerUpdateEvents::InternalThirtySecondNote => {
                    if clock_parameters.source_is_midi.load(Relaxed) {
                        continue;
                    }

                    let bpm = clock_parameters.internal_bpm.load(Relaxed);
                    module_parameters
                        .lfos
                        .iter()
                        .filter(|lfo| lfo.clock_synced.load(Relaxed))
                        .for_each(|lfo| {
                            lfo.set_synced_frequency_from_bpm(bpm);
                            lfo.sync_triggered.store(true, Relaxed);
                        });
                }

                SynthesizerUpdateEvents::ModMatrixUpdateRoute(destination_index, source_index) => {
                    module_parameters
                        .mod_matrix
                        .update_route(destination_index, source_index);

                    if let Err(e) = ui_update_sender
                        .send(UIUpdates::ModMatrixRoute(destination_index, source_index))
                    {
                        log::error!(target: "synthesizer::event_listener", "Failed to send mod matrix routes to the UI: {e}");
                    }
                }
                SynthesizerUpdateEvents::ModMatrixSAndHSpeed(speed) => {
                    module_parameters.mod_matrix.sandh_speed.store(speed);

                    if let Err(e) = ui_update_sender.send(UIUpdates::ModMatrixSAndHSpeed(speed)) {
                        log::error!(target: "synthesizer::event_listener", "Failed to send mod matrix sample and hold\
                         speed to the UI: \
                        {e}");
                    }
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synthesizer::patches::{parse_patch_str, system_patches};
    use accsyn_core::math::f32s_are_equal;
    use std::time::Duration;

    const RECEIVE_TIMEOUT: Duration = Duration::from_secs(2);

    /// Starts a real listener thread against factory-patch parameters. `Patches::new()` is the
    /// only way to build `Patches` from here; the LFO events under test never touch it.
    fn start_listener() -> (
        Sender<SynthesizerUpdateEvents>,
        Receiver<UIUpdates>,
        Arc<ModuleParameters>,
    ) {
        let (event_sender, ui_receiver, module_parameters, _) = start_listener_with_clock();
        (event_sender, ui_receiver, module_parameters)
    }

    /// As `start_listener`, also returning the clock parameters the listener was given.
    fn start_listener_with_clock() -> (
        Sender<SynthesizerUpdateEvents>,
        Receiver<UIUpdates>,
        Arc<ModuleParameters>,
        Arc<ClockParameters>,
    ) {
        let (_, content) = system_patches()[0];
        let module_parameters = Arc::new(parse_patch_str(content).expect("factory patch parses"));
        let clock_parameters = Arc::new(ClockParameters::default());
        let patches = Arc::new(Mutex::new(Patches::new().expect("patches initialize")));
        let (event_sender, event_receiver) = crossbeam_channel::unbounded();
        let (ui_sender, ui_receiver) = crossbeam_channel::unbounded();

        start_update_event_listener(
            event_receiver,
            Arc::clone(&module_parameters),
            Arc::clone(&clock_parameters),
            patches,
            ui_sender,
        );

        (
            event_sender,
            ui_receiver,
            module_parameters,
            clock_parameters,
        )
    }

    /// Events are handled in order, so once the echo of a trailing LFO range event arrives every
    /// earlier event has been fully handled. Returns the UI updates sent before that echo.
    fn drain_ui_updates_through_barrier(
        event_sender: &Sender<SynthesizerUpdateEvents>,
        ui_receiver: &Receiver<UIUpdates>,
    ) -> Vec<UIUpdates> {
        event_sender
            .send(SynthesizerUpdateEvents::LfoRange(LFO_INDEX_LFO1, 0.0))
            .unwrap();

        let mut updates = Vec::new();
        loop {
            match ui_receiver.recv_timeout(RECEIVE_TIMEOUT) {
                Ok(UIUpdates::LFORange(..)) => return updates,
                Ok(update) => updates.push(update),
                Err(e) => panic!("Listener never reached the barrier: {e}"),
            }
        }
    }

    /// Makes LFO 1 clock synced at a quarter note interval and leaves LFO 2 free running with the
    /// same interval, both with a synced frequency that is not the value any test expects.
    fn arrange_one_synced_and_one_free_lfo(module_parameters: &ModuleParameters) {
        let sentinel = 123.0;
        for (index, is_synced) in [(LfoIndex::Lfo1, true), (LfoIndex::Lfo2, false)] {
            let lfo = &module_parameters.lfos[index as usize];
            lfo.thirty_second_notes.store(8, Relaxed);
            lfo.clock_synced.store(is_synced, Relaxed);
            lfo.synced_frequency.store(sentinel);
            lfo.sync_triggered.store(false, Relaxed);
        }
    }

    fn expect_center_value_update(ui_receiver: &Receiver<UIUpdates>, expected_index: i32) -> f32 {
        match ui_receiver.recv_timeout(RECEIVE_TIMEOUT) {
            Ok(UIUpdates::LFOCenterValue(index, value)) => {
                assert_eq!(index, expected_index, "LFO index should be echoed back");
                value
            }
            other => panic!("Expected UIUpdates::LFOCenterValue, got: {other:?}"),
        }
    }

    fn expect_range_update(ui_receiver: &Receiver<UIUpdates>, expected_index: i32) -> f32 {
        match ui_receiver.recv_timeout(RECEIVE_TIMEOUT) {
            Ok(UIUpdates::LFORange(index, value)) => {
                assert_eq!(index, expected_index, "LFO index should be echoed back");
                value
            }
            other => panic!("Expected UIUpdates::LFORange, got: {other:?}"),
        }
    }

    /// Regression: the listener used to echo the normalized 0–1 slider input back to the UI
    /// instead of the converted −1..1 engine value, so the UI mis-scaled the center slider.
    #[test]
    fn lfo_center_value_event_echoes_converted_engine_value_to_ui() {
        let (event_sender, ui_receiver, module_parameters) = start_listener();
        let cases = [
            (LfoIndex::Vibrato, LFO_INDEX_VIBRATO),
            (LfoIndex::Lfo1, LFO_INDEX_LFO1),
            (LfoIndex::Lfo2, LFO_INDEX_LFO2),
        ];
        let normal_to_engine = [(0.0, -1.0), (0.5, 0.0), (1.0, 1.0)];

        for (lfo, lfo_index) in cases {
            for (normal_value, expected) in normal_to_engine {
                event_sender
                    .send(SynthesizerUpdateEvents::LfoCenterValue(
                        lfo_index,
                        normal_value,
                    ))
                    .unwrap();

                let echoed = expect_center_value_update(&ui_receiver, lfo_index);
                let stored = module_parameters.lfos[lfo as usize].center_value.load();

                assert!(
                    f32s_are_equal(echoed, expected),
                    "LFO {lfo_index}, normal {normal_value}: Expected echo: {expected}, got: {echoed:?}"
                );
                assert!(
                    f32s_are_equal(stored, expected),
                    "LFO {lfo_index}, normal {normal_value}: Expected stored: {expected}, got: {stored:?}"
                );
            }
        }
    }

    #[test]
    fn lfo_range_event_echoes_converted_engine_value_to_ui() {
        let (event_sender, ui_receiver, module_parameters) = start_listener();
        let cases = [
            (LfoIndex::Vibrato, LFO_INDEX_VIBRATO),
            (LfoIndex::Lfo1, LFO_INDEX_LFO1),
            (LfoIndex::Lfo2, LFO_INDEX_LFO2),
        ];
        let normal_to_engine = [
            (0.0, 0.0),
            (0.5, Defaults::LFO_MAX_RANGE / 2.0),
            (1.0, Defaults::LFO_MAX_RANGE),
        ];

        for (lfo, lfo_index) in cases {
            for (normal_value, expected) in normal_to_engine {
                event_sender
                    .send(SynthesizerUpdateEvents::LfoRange(lfo_index, normal_value))
                    .unwrap();

                let echoed = expect_range_update(&ui_receiver, lfo_index);
                let stored = module_parameters.lfos[lfo as usize].range.load();

                assert!(
                    f32s_are_equal(echoed, expected),
                    "LFO {lfo_index}, normal {normal_value}: Expected echo: {expected}, got: {echoed:?}"
                );
                assert!(
                    f32s_are_equal(stored, expected),
                    "LFO {lfo_index}, normal {normal_value}: Expected stored: {expected}, got: {stored:?}"
                );
            }
        }
    }

    /// An invalid LFO index must be ignored without ending the listener thread (the range arm
    /// once used `return`, which killed it).
    #[test]
    fn invalid_lfo_index_is_ignored_and_listener_keeps_running() {
        let (event_sender, ui_receiver, _) = start_listener();
        let invalid_index = 99;

        event_sender
            .send(SynthesizerUpdateEvents::LfoRange(invalid_index, 0.5))
            .unwrap();
        event_sender
            .send(SynthesizerUpdateEvents::LfoCenterValue(invalid_index, 0.5))
            .unwrap();
        event_sender
            .send(SynthesizerUpdateEvents::LfoRange(LFO_INDEX_LFO1, 1.0))
            .unwrap();

        let range = expect_range_update(&ui_receiver, LFO_INDEX_LFO1);

        assert!(
            f32s_are_equal(range, Defaults::LFO_MAX_RANGE),
            "Expected: {}, got: {range:?}",
            Defaults::LFO_MAX_RANGE
        );
    }

    #[test]
    fn clock_source_midi_event_switches_source_and_refreshes_only_synced_lfos() {
        let (event_sender, ui_receiver, module_parameters, clock_parameters) =
            start_listener_with_clock();
        arrange_one_synced_and_one_free_lfo(&module_parameters);
        clock_parameters.midi_bpm.store(60, Relaxed);
        clock_parameters.internal_bpm.store(120, Relaxed);

        event_sender
            .send(SynthesizerUpdateEvents::ClockSourceMidi(true))
            .unwrap();
        let updates = drain_ui_updates_through_barrier(&event_sender, &ui_receiver);

        assert!(clock_parameters.source_is_midi.load(Relaxed));
        assert!(
            updates
                .iter()
                .any(|u| matches!(u, UIUpdates::ClockSourceIsMidi(true))),
            "Expected ClockSourceIsMidi(true) in: {updates:?}"
        );
        // A quarter note at the midi clock's 60 bpm is 1s
        let synced = module_parameters.lfos[LfoIndex::Lfo1 as usize]
            .synced_frequency
            .load();
        let expected = 1.0;
        assert!(
            f32s_are_equal(synced, expected),
            "Expected: {expected}, got: {synced:?}"
        );
        let free = module_parameters.lfos[LfoIndex::Lfo2 as usize]
            .synced_frequency
            .load();
        let expected = 123.0;
        assert!(
            f32s_are_equal(free, expected),
            "Unsynced LFO must be untouched. Expected: {expected}, got: {free:?}"
        );

        event_sender
            .send(SynthesizerUpdateEvents::ClockSourceMidi(false))
            .unwrap();
        drain_ui_updates_through_barrier(&event_sender, &ui_receiver);

        assert!(!clock_parameters.source_is_midi.load(Relaxed));
        let synced = module_parameters.lfos[LfoIndex::Lfo1 as usize]
            .synced_frequency
            .load();
        let expected = 2.0; // internal clock's 120 bpm
        assert!(
            f32s_are_equal(synced, expected),
            "Expected: {expected}, got: {synced:?}"
        );
    }

    #[test]
    fn internal_clock_bpm_event_maps_the_normal_value_onto_the_bpm_range() {
        let (event_sender, ui_receiver, _, clock_parameters) = start_listener_with_clock();
        let cases = [
            (0.0, Defaults::MIN_BEATS_PER_MINUTE),
            (0.5, 210),
            (1.0, Defaults::MAX_BEATS_PER_MINUTE),
            (-1.0, Defaults::MIN_BEATS_PER_MINUTE),
            (2.0, Defaults::MAX_BEATS_PER_MINUTE),
        ];

        for (normal_value, expected) in cases {
            event_sender
                .send(SynthesizerUpdateEvents::InternalClockBPM(normal_value))
                .unwrap();
            let updates = drain_ui_updates_through_barrier(&event_sender, &ui_receiver);

            let stored = clock_parameters.internal_bpm.load(Relaxed);
            assert_eq!(stored, expected, "normal {normal_value}");
            let expected_ui = i32::from(expected);
            assert!(
                updates
                    .iter()
                    .any(|u| matches!(u, UIUpdates::InternalClockBPM(bpm) if *bpm == expected_ui)),
                "normal {normal_value}: Expected InternalClockBPM({expected_ui}) in: {updates:?}"
            );
        }
    }

    #[test]
    fn internal_clock_bpm_event_updates_display_and_synced_lfos_when_internal_is_the_source() {
        let (event_sender, ui_receiver, module_parameters, _) = start_listener_with_clock();
        arrange_one_synced_and_one_free_lfo(&module_parameters);

        event_sender
            .send(SynthesizerUpdateEvents::InternalClockBPM(1.0))
            .unwrap();
        let updates = drain_ui_updates_through_barrier(&event_sender, &ui_receiver);

        let expected_bpm = i32::from(Defaults::MAX_BEATS_PER_MINUTE);
        assert!(
            updates
                .iter()
                .any(|u| matches!(u, UIUpdates::ClockBPM(bpm) if *bpm == expected_bpm)),
            "Expected ClockBPM({expected_bpm}) in: {updates:?}"
        );
        // A quarter note at 400 bpm is 150ms
        let synced = module_parameters.lfos[LfoIndex::Lfo1 as usize]
            .synced_frequency
            .load();
        let expected = 1.0 / 0.15;
        assert!(
            f32s_are_equal(synced, expected),
            "Expected: {expected}, got: {synced:?}"
        );
        let free = module_parameters.lfos[LfoIndex::Lfo2 as usize]
            .synced_frequency
            .load();
        let expected = 123.0;
        assert!(
            f32s_are_equal(free, expected),
            "Unsynced LFO must be untouched. Expected: {expected}, got: {free:?}"
        );
    }

    #[test]
    fn internal_clock_bpm_event_does_not_touch_display_or_lfos_when_midi_is_the_source() {
        let (event_sender, ui_receiver, module_parameters, clock_parameters) =
            start_listener_with_clock();
        arrange_one_synced_and_one_free_lfo(&module_parameters);
        clock_parameters.source_is_midi.store(true, Relaxed);

        event_sender
            .send(SynthesizerUpdateEvents::InternalClockBPM(1.0))
            .unwrap();
        let updates = drain_ui_updates_through_barrier(&event_sender, &ui_receiver);

        assert_eq!(
            clock_parameters.internal_bpm.load(Relaxed),
            Defaults::MAX_BEATS_PER_MINUTE,
            "the internal bpm is still stored while it is not the active source"
        );
        assert!(
            !updates.iter().any(|u| matches!(u, UIUpdates::ClockBPM(_))),
            "midi is the source so the bpm display must not change: {updates:?}"
        );
        let synced = module_parameters.lfos[LfoIndex::Lfo1 as usize]
            .synced_frequency
            .load();
        let expected = 123.0;
        assert!(
            f32s_are_equal(synced, expected),
            "Expected: {expected}, got: {synced:?}"
        );
    }

    #[test]
    fn midi_thirty_second_note_is_ignored_when_internal_is_the_source() {
        let (event_sender, ui_receiver, module_parameters, clock_parameters) =
            start_listener_with_clock();
        arrange_one_synced_and_one_free_lfo(&module_parameters);
        let midi_bpm_before = clock_parameters.midi_bpm.load(Relaxed);

        for _ in 0..2 {
            event_sender
                .send(SynthesizerUpdateEvents::MidiThirtySecondNote)
                .unwrap();
        }
        let updates = drain_ui_updates_through_barrier(&event_sender, &ui_receiver);

        assert!(updates.is_empty(), "Unexpected UI updates: {updates:?}");
        assert_eq!(clock_parameters.midi_bpm.load(Relaxed), midi_bpm_before);
        assert!(
            !module_parameters.lfos[LfoIndex::Lfo1 as usize]
                .sync_triggered
                .load(Relaxed)
        );
    }

    #[test]
    fn midi_thirty_second_note_events_derive_bpm_and_trigger_synced_lfos() {
        let (event_sender, ui_receiver, module_parameters, clock_parameters) =
            start_listener_with_clock();
        arrange_one_synced_and_one_free_lfo(&module_parameters);
        clock_parameters.source_is_midi.store(true, Relaxed);
        let note_interval = Duration::from_millis(62); // about 121 bpm

        // The first note only starts the measurement
        event_sender
            .send(SynthesizerUpdateEvents::MidiThirtySecondNote)
            .unwrap();
        let updates = drain_ui_updates_through_barrier(&event_sender, &ui_receiver);
        assert!(updates.is_empty(), "Unexpected UI updates: {updates:?}");

        thread::sleep(note_interval);
        event_sender
            .send(SynthesizerUpdateEvents::MidiThirtySecondNote)
            .unwrap();
        let updates = drain_ui_updates_through_barrier(&event_sender, &ui_receiver);

        let bpm = clock_parameters.midi_bpm.load(Relaxed);
        // Sleeping never undershoots, so the measured tempo can only be at or below the ideal one
        assert!(
            (Defaults::MIN_BEATS_PER_MINUTE..=121).contains(&bpm),
            "Expected a bpm of at most 121, got: {bpm}"
        );
        let expected_ui = i32::from(bpm);
        assert!(
            updates
                .iter()
                .any(|u| matches!(u, UIUpdates::ClockBPM(shown) if *shown == expected_ui)),
            "Expected ClockBPM({expected_ui}) in: {updates:?}"
        );
        assert!(
            module_parameters.lfos[LfoIndex::Lfo1 as usize]
                .sync_triggered
                .load(Relaxed),
            "the synced LFO should be triggered"
        );
        assert!(
            !module_parameters.lfos[LfoIndex::Lfo2 as usize]
                .sync_triggered
                .load(Relaxed),
            "the free running LFO must not be triggered"
        );
    }

    #[test]
    fn internal_thirty_second_note_triggers_synced_lfos_when_internal_is_the_source() {
        let (event_sender, ui_receiver, module_parameters, clock_parameters) =
            start_listener_with_clock();
        arrange_one_synced_and_one_free_lfo(&module_parameters);
        clock_parameters.internal_bpm.store(120, Relaxed);

        event_sender
            .send(SynthesizerUpdateEvents::InternalThirtySecondNote)
            .unwrap();
        drain_ui_updates_through_barrier(&event_sender, &ui_receiver);

        assert!(
            module_parameters.lfos[LfoIndex::Lfo1 as usize]
                .sync_triggered
                .load(Relaxed),
            "the synced LFO should be triggered"
        );
        let synced = module_parameters.lfos[LfoIndex::Lfo1 as usize]
            .synced_frequency
            .load();
        let expected = 2.0;
        assert!(
            f32s_are_equal(synced, expected),
            "Expected: {expected}, got: {synced:?}"
        );
        assert!(
            !module_parameters.lfos[LfoIndex::Lfo2 as usize]
                .sync_triggered
                .load(Relaxed),
            "the free running LFO must not be triggered"
        );
    }

    #[test]
    fn internal_thirty_second_note_is_ignored_when_midi_is_the_source() {
        let (event_sender, ui_receiver, module_parameters, clock_parameters) =
            start_listener_with_clock();
        arrange_one_synced_and_one_free_lfo(&module_parameters);
        clock_parameters.source_is_midi.store(true, Relaxed);

        event_sender
            .send(SynthesizerUpdateEvents::InternalThirtySecondNote)
            .unwrap();
        drain_ui_updates_through_barrier(&event_sender, &ui_receiver);

        assert!(
            !module_parameters.lfos[LfoIndex::Lfo1 as usize]
                .sync_triggered
                .load(Relaxed)
        );
    }

    #[test]
    fn lfo_frequency_event_sets_the_synced_frequency_from_the_current_clock_source() {
        let (event_sender, ui_receiver, module_parameters, clock_parameters) =
            start_listener_with_clock();
        clock_parameters.internal_bpm.store(120, Relaxed);
        clock_parameters.midi_bpm.store(60, Relaxed);
        let lfo = &module_parameters.lfos[LfoIndex::Lfo1 as usize];

        // Normal 1.0 is the 32nd note interval (1 note); 0.0 is thirty-two bars (1024 notes)
        let cases = [
            (false, 1.0, 1, 16.0),
            (true, 1.0, 1, 8.0),
            (false, 0.0, 1024, 1.0 / 64.0),
        ];

        for (source_is_midi, normal_value, expected_notes, expected_hz) in cases {
            clock_parameters
                .source_is_midi
                .store(source_is_midi, Relaxed);
            event_sender
                .send(SynthesizerUpdateEvents::LfoFrequency(
                    LFO_INDEX_LFO1,
                    normal_value,
                ))
                .unwrap();
            drain_ui_updates_through_barrier(&event_sender, &ui_receiver);

            assert_eq!(
                lfo.thirty_second_notes.load(Relaxed),
                expected_notes,
                "midi source {source_is_midi}, normal {normal_value}"
            );
            let actual = lfo.synced_frequency.load();
            assert!(
                f32s_are_equal(actual, expected_hz),
                "midi source {source_is_midi}, normal {normal_value}: Expected: {expected_hz}, got: {actual:?}"
            );
        }
    }

    #[test]
    fn polarity_and_soft_clip_events_are_echoed_to_the_ui() {
        let (event_sender, ui_receiver, _) = start_listener();

        event_sender
            .send(SynthesizerUpdateEvents::PolarityFlipped(true))
            .unwrap();
        event_sender
            .send(SynthesizerUpdateEvents::SoftClipEnabled(true))
            .unwrap();
        let updates = drain_ui_updates_through_barrier(&event_sender, &ui_receiver);

        assert!(
            updates
                .iter()
                .any(|u| matches!(u, UIUpdates::PolarityIsFlipped(true))),
            "Expected PolarityIsFlipped(true) in: {updates:?}"
        );
        assert!(
            updates
                .iter()
                .any(|u| matches!(u, UIUpdates::SoftClipEnabled(true))),
            "Expected SoftClipEnabled(true) in: {updates:?}"
        );
    }
}
