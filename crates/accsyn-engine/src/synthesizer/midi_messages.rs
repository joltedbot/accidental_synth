use crate::modules::oscillator::OscillatorParameters;
use crate::synthesizer::midi_value_converters::scaled_velocity_from_normal_value;
use crate::synthesizer::set_parameters::{
    set_envelope_inverted, set_envelope_legato, set_oscillator_course_tune,
    set_oscillator_fine_tune, set_oscillator_pitch_envelope_amount,
    set_oscillator_shape_parameter1, set_oscillator_shape_parameter2,
    set_oscillator_shape_parameter3, set_oscillator_wave_shape,
};
use crate::synthesizer::{
    CurrentNote, KeyboardParameters, MidiGateEvent, MidiNoteEvent, ModuleParameters,
    midi_value_converters,
};
use accsyn_core::defaults::Defaults;
use accsyn_core::math::{normalize_midi_value, store_f32_as_atomic_u32};
use accsyn_core::synth_events::{EnvelopeIndex, OscillatorIndex, SynthesizerUpdateEvents};
use accsyn_core::ui_events::UIUpdates;
use crossbeam_channel::Sender;
use std::sync::Arc;
use std::sync::atomic::Ordering::{Relaxed, Release};

pub(crate) fn send_ui_update(ui_update_sender: &Sender<UIUpdates>, update: UIUpdates) {
    if let Err(e) = ui_update_sender.send(update) {
        log::error!(target: "synthesizer::midi", "Failed to send UI update: {e}");
    }
}

pub fn action_midi_note_events(
    midi_events: MidiNoteEvent,
    module_parameters: &Arc<ModuleParameters>,
) {
    let gate_event = match midi_events {
        MidiNoteEvent::NoteOn => {
            for lfo in &module_parameters.lfos {
                lfo.gate_flag.store(true, Relaxed);
            }
            for oscillator in &module_parameters.oscillators {
                oscillator.gate_flag.store(true, Release);
            }

            MidiGateEvent::GateOn as u8
        }
        MidiNoteEvent::NoteOff => MidiGateEvent::GateOff as u8,
        MidiNoteEvent::Reset => MidiGateEvent::Reset as u8,
    };

    for envelope in &module_parameters.envelopes {
        envelope.gate_flag.store(gate_event, Relaxed);
    }
}

pub fn process_midi_program_change_message(
    ui_update_sender: &Sender<UIUpdates>,
    synthesizer_update_sender: &Sender<SynthesizerUpdateEvents>,
    program_number: u8,
) {
    log::debug!(target: "synthesizer::midi", "Program change received: {program_number}");

    if let Err(e) = synthesizer_update_sender.send(SynthesizerUpdateEvents::PatchChanged(
        i32::from(program_number),
    )) {
        log::error!(target: "synthesizer::midi", "Failed to send program change to synthesizer: {e}");
    }
    send_ui_update(
        ui_update_sender,
        UIUpdates::Patches(i32::from(program_number)),
    );
}

pub fn process_midi_channel_pressure_message(parameters: &KeyboardParameters, pressure_value: u8) {
    log::debug!(target: "synthesizer::midi", "Channel pressure received: {pressure_value}");
    let aftertouch_amount = normalize_midi_value(pressure_value);
    parameters.aftertouch_amount.store(aftertouch_amount);
}

pub fn process_midi_pitch_bend_message(
    oscillators: &[OscillatorParameters; 4],
    range: u8,
    bend_amount: u16,
) {
    log::debug!(target: "synthesizer::midi", "Pitch bend received: amount={bend_amount}, range={range}");
    midi_value_converters::update_current_note_from_midi_pitch_bend(
        bend_amount,
        range,
        oscillators,
    );
}

pub fn process_midi_reset_message(module_parameters: &Arc<ModuleParameters>) {
    log::debug!(target: "synthesizer::midi", "Note off");
    action_midi_note_events(MidiNoteEvent::Reset, module_parameters);
}

pub fn process_midi_note_off_message(module_parameters: &Arc<ModuleParameters>) {
    log::debug!(target: "synthesizer::midi", "Note off");
    action_midi_note_events(MidiNoteEvent::NoteOff, module_parameters);
}

pub fn process_midi_note_on_message(
    module_parameters: &Arc<ModuleParameters>,
    current_note: &Arc<CurrentNote>,
    midi_note: u8,
    velocity: u8,
    ui_update_sender: &Sender<UIUpdates>,
) {
    log::debug!(target: "synthesizer::midi", "Note on: note={midi_note}, velocity={velocity}");

    let scaled_velocity = scaled_velocity_from_normal_value(
        module_parameters.keyboard.velocity_curve.load(),
        normalize_midi_value(velocity),
    );

    store_f32_as_atomic_u32(&current_note.velocity, scaled_velocity);
    current_note.midi_note.store(midi_note, Relaxed);

    module_parameters
        .filter
        .current_note_number
        .store(midi_note, Relaxed);

    action_midi_note_events(MidiNoteEvent::NoteOn, module_parameters);

    let note_name = Defaults::midi_note_name(midi_note);
    send_ui_update(ui_update_sender, UIUpdates::MidiScreen(note_name));
}

pub(crate) fn update_envelope_inverted(
    module_parameters: &Arc<ModuleParameters>,
    ui_update_sender: &Sender<UIUpdates>,
    envelope_index: EnvelopeIndex,
    normal_value: f32,
) {
    set_envelope_inverted(
        &module_parameters.envelopes[envelope_index as usize],
        normal_value,
    );

    send_ui_update(
        ui_update_sender,
        UIUpdates::EnvelopeInverted(envelope_index as i32, normal_value),
    );
}

pub(crate) fn update_envelope_legato(
    module_parameters: &Arc<ModuleParameters>,
    ui_update_sender: &Sender<UIUpdates>,
    envelope_index: EnvelopeIndex,
    normal_value: f32,
) {
    set_envelope_legato(
        &module_parameters.envelopes[envelope_index as usize],
        normal_value,
    );

    send_ui_update(
        ui_update_sender,
        UIUpdates::EnvelopeLegato(envelope_index as i32, normal_value),
    );
}

pub(crate) fn update_oscillator_fine_tune(
    module_parameters: &Arc<ModuleParameters>,
    ui_update_sender: &Sender<UIUpdates>,
    oscillator_index: OscillatorIndex,
    fine_tune_normal_value: f32,
) {
    let cents = set_oscillator_fine_tune(
        &module_parameters.oscillators[oscillator_index as usize],
        fine_tune_normal_value,
    );

    send_ui_update(
        ui_update_sender,
        UIUpdates::OscillatorFineTune(
            oscillator_index as i32,
            fine_tune_normal_value,
            i32::from(cents),
        ),
    );
}

pub(crate) fn update_oscillator_course_tune(
    module_parameters: &Arc<ModuleParameters>,
    ui_update_sender: &Sender<UIUpdates>,
    value: u8,
    oscillator_index: OscillatorIndex,
) {
    let course_tune = set_oscillator_course_tune(
        &module_parameters.oscillators[oscillator_index as usize],
        normalize_midi_value(value),
    );

    send_ui_update(
        ui_update_sender,
        UIUpdates::OscillatorCourseTune(oscillator_index as i32, i32::from(course_tune)),
    );
}

pub(crate) fn update_oscillator_shape(
    module_parameters: &Arc<ModuleParameters>,
    ui_update_sender: &Sender<UIUpdates>,
    normal_value: f32,
    oscillator_index: OscillatorIndex,
) {
    let shape_index = set_oscillator_wave_shape(
        &module_parameters.oscillators[oscillator_index as usize],
        normal_value,
    );
    send_ui_update(
        ui_update_sender,
        UIUpdates::OscillatorWaveShape(oscillator_index as i32, i32::from(shape_index)),
    );
}

pub(crate) fn update_oscillator_parameter_3(
    module_parameters: &Arc<ModuleParameters>,
    ui_update_sender: &Sender<UIUpdates>,
    parameter3_value: f32,
    oscillator_index: OscillatorIndex,
) {
    set_oscillator_shape_parameter3(
        &module_parameters.oscillators[oscillator_index as usize],
        parameter3_value,
    );
    send_ui_update(
        ui_update_sender,
        UIUpdates::OscillatorParameter3(oscillator_index as i32, parameter3_value),
    );
}

pub(crate) fn update_oscillator_parameter_2(
    module_parameters: &Arc<ModuleParameters>,
    ui_update_sender: &Sender<UIUpdates>,
    parameter2_value: f32,
    oscillator_index: OscillatorIndex,
) {
    set_oscillator_shape_parameter2(
        &module_parameters.oscillators[oscillator_index as usize],
        parameter2_value,
    );
    send_ui_update(
        ui_update_sender,
        UIUpdates::OscillatorParameter2(oscillator_index as i32, parameter2_value),
    );
}

pub(crate) fn update_oscillator_parameter_1(
    module_parameters: &Arc<ModuleParameters>,
    ui_update_sender: &Sender<UIUpdates>,
    parameter1_value: f32,
    oscillator_index: OscillatorIndex,
) {
    set_oscillator_shape_parameter1(
        &module_parameters.oscillators[oscillator_index as usize],
        parameter1_value,
    );

    send_ui_update(
        ui_update_sender,
        UIUpdates::OscillatorParameter1(oscillator_index as i32, parameter1_value),
    );
}

pub(crate) fn update_oscillator_pitch_amount(
    module_parameters: &Arc<ModuleParameters>,
    ui_update_sender: &Sender<UIUpdates>,
    pitch_envelope_amount: f32,
    oscillator_index: OscillatorIndex,
) {
    let scaled_amount = set_oscillator_pitch_envelope_amount(
        &module_parameters.oscillators[oscillator_index as usize],
        pitch_envelope_amount,
    );
    send_ui_update(
        ui_update_sender,
        UIUpdates::OscillatorPitchEnvelopeAmount(oscillator_index as i32, scaled_amount),
    );
}

#[cfg(test)]
mod tests {
    use accsyn_core::defaults::Defaults;

    #[test]
    fn midi_note_frequencies_covers_all_valid_notes() {
        for note in 0u8..=127 {
            let _ = Defaults::MIDI_NOTE_FREQUENCIES[note as usize];
        }
    }

    #[test]
    fn midi_note_frequency_index_mask_keeps_index_in_range() {
        for note in 128u8..=255 {
            let index = note as usize & 0x7F;
            assert!(index < Defaults::MIDI_NOTE_FREQUENCIES.len());
        }
    }
}
