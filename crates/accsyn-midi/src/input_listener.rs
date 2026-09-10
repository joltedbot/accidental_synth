use crate::constants::{
    CC_MESSAGE_NUMBER_BYTE_INDEX, CC_MESSAGE_VALUE_BYTE_INDEX, CHANNEL_PRESSURE_VALUE_BYTE_INDEX,
    MESSAGE_STATUS_BYTE_CHANNEL_MASK, MESSAGE_STATUS_BYTE_INDEX, MESSAGE_STATUS_BYTE_TYPE_MASK,
    MESSAGE_TYPE_IGNORE_LIST, MIDI_INPUT_CLIENT_NAME, MIDI_INPUT_CONNECTION_NAME,
    NON_CHANNEL_MESSAGE_BYTES, NOTE_MESSAGE_NUMBER_BYTE_INDEX, NOTE_MESSAGE_VELOCITY_BYTE_INDEX,
    PITCH_BEND_MESSAGE_LSB_BYTE_INDEX, PITCH_BEND_MESSAGE_MSB_BYTE_INDEX,
    PROGRAM_CHANGE_VALUE_BYTE_INDEX, RAW_CHANNEL_TO_USER_READABLE_CHANNEL_OFFSET,
};
use crate::{ChannelRole, Status, control_change};
use accsyn_core::midi_events::MidiEvent;
use anyhow::Result;
use crossbeam_channel::Sender;
use midir::{MidiInput, MidiInputConnection, MidiInputPort};
use std::sync::{Arc, Mutex, PoisonError};

pub(crate) fn create_midi_input_listener(
    input_port: &MidiInputPort,
    current_input_channel_arc: Arc<Mutex<Option<u8>>>,
    current_effects_channel_arc: Arc<Mutex<Option<u8>>>,
    midi_message_sender: Sender<MidiEvent>,
    current_note_arc: Arc<Mutex<Option<u8>>>,
) -> Result<MidiInputConnection<()>> {
    let mut midi_input = MidiInput::new(MIDI_INPUT_CLIENT_NAME)?;
    midi_input.ignore(MESSAGE_TYPE_IGNORE_LIST);

    let connection_result = midi_input.connect(
        input_port,
        MIDI_INPUT_CONNECTION_NAME,
        move |_, message, ()| {
            process_midi_message(
                message,
                &current_input_channel_arc,
                &current_effects_channel_arc,
                &midi_message_sender,
                &current_note_arc,
            );
        },
        (),
    )?;

    Ok(connection_result)
}

pub(crate) fn process_midi_message(
    message: &[u8],
    current_input_channel_arc: &Arc<Mutex<Option<u8>>>,
    current_effects_channel_arc: &Arc<Mutex<Option<u8>>>,
    midi_message_sender: &Sender<MidiEvent>,
    current_note_arc: &Arc<Mutex<Option<u8>>>,
) {
    if message.is_empty() {
        return;
    }

    let is_channel_message = NON_CHANNEL_MESSAGE_BYTES
        .binary_search(&message[0])
        .is_err();
    let message_channel = channel_from_status_byte(message[MESSAGE_STATUS_BYTE_INDEX]);

    let current_input_channel = current_input_channel_arc
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let message_is_input_channel =
        valid_input_message_channel(message_channel, *current_input_channel);
    let current_effects_channel = current_effects_channel_arc
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let message_is_effects_channel = *current_effects_channel != *current_input_channel
        && valid_effects_message_channel(message_channel, *current_effects_channel);

    if is_channel_message && !message_is_input_channel && !message_is_effects_channel {
        log::trace!(target: "midi::input", "Dropping message {message:?} for non-matching channel {message_channel}");
        return;
    }

    let channel_role = if is_channel_message && message_is_effects_channel {
        ChannelRole::Effects
    } else {
        ChannelRole::Input
    };

    let Some(event) = event_from_message_status(message, channel_role, current_note_arc) else {
        return;
    };

    if let Err(err) = midi_message_sender.send(event) {
        log::error!(
        target: "midi::input",
        "Could not send MIDI message to the synthesizer module: {err}"
        );
    }
}

fn valid_input_message_channel(message_channel: u8, current_channel: Option<u8>) -> bool {
    if current_channel.is_none() {
        return true;
    }

    if let Some(channel) = current_channel
        && channel == message_channel
    {
        return true;
    }

    false
}

fn valid_effects_message_channel(message_channel: u8, current_channel: Option<u8>) -> bool {
    if let Some(channel) = current_channel
        && channel == message_channel
    {
        return true;
    }

    false
}

fn event_from_message_status(
    message: &[u8],
    channel_role: ChannelRole,
    current_note_arc: &Arc<Mutex<Option<u8>>>,
) -> Option<MidiEvent> {
    let message_status = message_status_from_status_byte(message[MESSAGE_STATUS_BYTE_INDEX]);

    match channel_role {
        ChannelRole::Effects => {
            if message_status == Status::ControlChange {
                process_effects_cc_message(message)
            } else {
                log::debug!(target: "midi::input", "Unhandled MIDI status type: 0x{:02X}", message[MESSAGE_STATUS_BYTE_INDEX]);
                None
            }
        }
        ChannelRole::Input => match message_status {
            Status::NoteOn => process_note_on_message(message, current_note_arc),
            Status::NoteOff => process_note_off_message(message, current_note_arc),
            Status::ControlChange => process_input_cc_message(message),
            Status::PitchBend => process_pitch_bend_message(message),
            Status::ProgramChange => process_program_change_message(message),
            Status::ChannelPressure => process_channel_pressure_message(message),
            Status::Stop => Some(MidiEvent::Stop),
            Status::Clock => Some(MidiEvent::Clock),
            Status::Reset => Some(MidiEvent::Reset),
            _ => {
                log::debug!(target: "midi::input", "Unhandled MIDI status type: 0x{:02X}", message[MESSAGE_STATUS_BYTE_INDEX]);
                None
            }
        },
    }
}

fn process_program_change_message(message: &[u8]) -> Option<MidiEvent> {
    let program_number = *message.get(PROGRAM_CHANGE_VALUE_BYTE_INDEX)?;
    Some(MidiEvent::ProgramChange(program_number))
}

fn process_channel_pressure_message(message: &[u8]) -> Option<MidiEvent> {
    let pressure_amount = *message.get(CHANNEL_PRESSURE_VALUE_BYTE_INDEX)?;
    Some(MidiEvent::ChannelPressure(pressure_amount))
}

fn process_pitch_bend_message(message: &[u8]) -> Option<MidiEvent> {
    let amount_most_significant_byte = *message.get(PITCH_BEND_MESSAGE_MSB_BYTE_INDEX)?;
    let amount_least_significant_byte = *message.get(PITCH_BEND_MESSAGE_LSB_BYTE_INDEX)?;
    let pitch_bend_amount =
        u16::from(amount_most_significant_byte) << 7 | u16::from(amount_least_significant_byte);
    Some(MidiEvent::PitchBend(pitch_bend_amount))
}

fn process_input_cc_message(message: &[u8]) -> Option<MidiEvent> {
    let cc_number = *message.get(CC_MESSAGE_NUMBER_BYTE_INDEX)?;
    let cc_value = *message.get(CC_MESSAGE_VALUE_BYTE_INDEX)?;
    log::trace!(target: "midi::input", "CC Message number {cc_number} value {cc_value} received");
    control_change::get_supported_input_cc_from_cc_number(cc_number, cc_value)
        .map(MidiEvent::ControlChange)
}

fn process_effects_cc_message(message: &[u8]) -> Option<MidiEvent> {
    let cc_number = *message.get(CC_MESSAGE_NUMBER_BYTE_INDEX)?;
    let cc_value = *message.get(CC_MESSAGE_VALUE_BYTE_INDEX)?;
    log::trace!(target: "midi::input", "Effects CC Message number {cc_number} value {cc_value} received");
    control_change::get_supported_effects_cc_from_cc_number(cc_number, cc_value)
        .map(MidiEvent::EffectsControlChange)
}

fn process_note_off_message(
    message: &[u8],
    current_note_arc: &Arc<Mutex<Option<u8>>>,
) -> Option<MidiEvent> {
    let midi_note = *message.get(NOTE_MESSAGE_NUMBER_BYTE_INDEX)?;
    log::trace!(target: "midi::input", "Note Off Message {midi_note:?} received");

    let mut current_note = current_note_arc
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    match *current_note {
        Some(note) if note == midi_note => {
            *current_note = None;
            Some(MidiEvent::NoteOff)
        }
        _ => None,
    }
}

fn process_note_on_message(
    message: &[u8],
    current_note_arc: &Arc<Mutex<Option<u8>>>,
) -> Option<MidiEvent> {
    let midi_note = *message.get(NOTE_MESSAGE_NUMBER_BYTE_INDEX)?;
    let midi_velocity = *message.get(NOTE_MESSAGE_VELOCITY_BYTE_INDEX)?;

    log::trace!(target: "midi::input", "Note On Message {midi_note:?} Velocity {midi_velocity} received");

    let mut current_note = current_note_arc
        .lock()
        .unwrap_or_else(PoisonError::into_inner);

    if midi_velocity > 0 {
        *current_note = Some(midi_note);
        return Some(MidiEvent::NoteOn(midi_note, midi_velocity));
    }

    if matches!(*current_note, Some(note) if note == midi_note) {
        *current_note = None;
        return Some(MidiEvent::NoteOff);
    }

    None
}

fn channel_from_status_byte(status: u8) -> u8 {
    let raw_message_channel = status & MESSAGE_STATUS_BYTE_CHANNEL_MASK;
    raw_message_channel + RAW_CHANNEL_TO_USER_READABLE_CHANNEL_OFFSET
}

fn message_status_from_status_byte(status: u8) -> Status {
    let status_type = if status >= 0xF0 {
        status
    } else {
        status & MESSAGE_STATUS_BYTE_TYPE_MASK
    };

    match status_type {
        0x80 => Status::NoteOff,
        0x90 => Status::NoteOn,
        0xA0 => Status::PolyphonicKeyPressure,
        0xB0 => Status::ControlChange,
        0xC0 => Status::ProgramChange,
        0xD0 => Status::ChannelPressure,
        0xE0 => Status::PitchBend,
        0xFC => Status::Stop,
        0xF8 => Status::Clock,
        0xFF => Status::Reset,
        _ => Status::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use accsyn_core::midi_events::{CC, FxCC};
    use crossbeam_channel::unbounded;

    /// Feeds `message` through `process_midi_message` with the given starting input-channel filter
    /// (`None` = omni), no effects channel, and current-note state, and returns the event it sent
    /// (if any) alongside the resulting current-note state, so a test can assert on both in one
    /// call.
    fn process(
        message: &[u8],
        current_channel: Option<u8>,
        current_note: Option<u8>,
    ) -> (Option<MidiEvent>, Option<u8>) {
        process_with_channels(message, current_channel, None, current_note)
    }

    /// Like [`process`], but also sets the effects-channel filter — for exercising effects-CC
    /// routing and the input/effects channel-collision rule. `current_input_channel` `None` is
    /// omni; `current_effects_channel` `None` disables the effects channel.
    fn process_with_channels(
        message: &[u8],
        current_input_channel: Option<u8>,
        current_effects_channel: Option<u8>,
        current_note: Option<u8>,
    ) -> (Option<MidiEvent>, Option<u8>) {
        let (tx, rx) = unbounded::<MidiEvent>();
        let input_channel_arc = Arc::new(Mutex::new(current_input_channel));
        let effects_channel_arc = Arc::new(Mutex::new(current_effects_channel));
        let note_arc = Arc::new(Mutex::new(current_note));

        process_midi_message(
            message,
            &input_channel_arc,
            &effects_channel_arc,
            &tx,
            &note_arc,
        );

        let event = rx.try_recv().ok();
        let resulting_note = *note_arc.lock().unwrap();
        (event, resulting_note)
    }

    #[test]
    fn process_midi_message_does_not_panic_or_emit_on_empty_message() {
        let (event, note) = process(&[], None, Some(60));
        assert_eq!(event, None, "empty message must not produce an event");
        assert_eq!(note, Some(60), "empty message must not mutate note state");
    }

    #[test]
    fn process_midi_message_does_not_panic_or_emit_on_single_byte_note_on_status() {
        // 0x90 = Note On ch 1, but no subsequent bytes
        let (event, note) = process(&[0x90], None, Some(60));
        assert_eq!(event, None, "truncated message must not produce an event");
        assert_eq!(
            note,
            Some(60),
            "truncated message must not mutate note state"
        );
    }

    #[test]
    fn process_midi_message_does_not_panic_or_emit_on_two_byte_note_on_message() {
        // 0x90 = Note On, note=60, missing velocity byte
        let (event, note) = process(&[0x90, 60], None, Some(60));
        assert_eq!(event, None, "truncated message must not produce an event");
        assert_eq!(
            note,
            Some(60),
            "truncated message must not mutate note state"
        );
    }

    #[test]
    fn process_midi_message_does_not_panic_or_emit_on_truncated_control_and_channel_messages() {
        // Control Change missing its value byte, Channel Pressure missing its value byte,
        // Program Change missing its value byte, Pitch Bend missing both data bytes.
        for message in [
            [0xB0].as_slice(),
            [0xB0, 1].as_slice(),
            [0xD0].as_slice(),
            [0xC0].as_slice(),
            [0xE0].as_slice(),
            [0xE0, 0].as_slice(),
        ] {
            let (event, note) = process(message, None, Some(60));
            assert_eq!(
                event, None,
                "truncated message {message:?} must not produce an event"
            );
            assert_eq!(
                note,
                Some(60),
                "truncated message {message:?} must not mutate note state"
            );
        }
    }

    #[test]
    fn note_on_sends_event_and_sets_current_note() {
        let (event, note) = process(&[0x90, 60, 100], None, None);
        assert_eq!(event, Some(MidiEvent::NoteOn(60, 100)));
        assert_eq!(note, Some(60));
    }

    #[test]
    fn note_on_zero_velocity_acts_as_note_off_for_the_current_note() {
        let (event, note) = process(&[0x90, 60, 0], None, Some(60));
        assert_eq!(event, Some(MidiEvent::NoteOff));
        assert_eq!(note, None);
    }

    #[test]
    fn note_on_zero_velocity_for_a_non_current_note_produces_no_event_and_no_state_change() {
        let (event, note) = process(&[0x90, 60, 0], None, Some(61));
        assert_eq!(event, None);
        assert_eq!(note, Some(61), "the actually-held note must be left alone");
    }

    #[test]
    fn note_off_releases_the_current_note() {
        let (event, note) = process(&[0x80, 60, 0], None, Some(60));
        assert_eq!(event, Some(MidiEvent::NoteOff));
        assert_eq!(note, None);
    }

    #[test]
    fn note_off_for_an_older_non_current_note_produces_no_event_and_no_state_change() {
        // Note 61 was released after note 60 (the sustained note) started, so 60 is current and
        // an off for the stale note 61 must be ignored rather than releasing the wrong note.
        let (event, note) = process(&[0x80, 61, 0], None, Some(60));
        assert_eq!(event, None);
        assert_eq!(note, Some(60), "the actually-held note must be left alone");
    }

    #[test]
    fn omni_mode_accepts_any_channel() {
        // Status nibble 0x90 | 5 = channel 6 (raw nibble 5 + 1-based offset)
        let (event, _) = process(&[0x95, 60, 100], None, None);
        assert_eq!(event, Some(MidiEvent::NoteOn(60, 100)));
    }

    #[test]
    fn matching_channel_filter_accepts_the_message() {
        // Status nibble 0x90 | 5 -> user-readable channel 6
        let (event, _) = process(&[0x95, 60, 100], Some(6), None);
        assert_eq!(event, Some(MidiEvent::NoteOn(60, 100)));
    }

    #[test]
    fn non_matching_channel_filter_rejects_the_message_and_state() {
        // Status nibble 0x90 | 5 -> user-readable channel 6, filter set to channel 7.
        let (event, note) = process(&[0x95, 60, 100], Some(7), Some(40));
        assert_eq!(event, None);
        assert_eq!(
            note,
            Some(40),
            "a channel-rejected message must not mutate note state either"
        );
    }

    #[test]
    fn pitch_bend_reports_minimum_center_and_maximum_values() {
        // [status, LSB, MSB]
        let (minimum, _) = process(&[0xE0, 0x00, 0x00], None, None);
        assert_eq!(minimum, Some(MidiEvent::PitchBend(0)));

        let (center, _) = process(&[0xE0, 0x00, 0x40], None, None);
        assert_eq!(center, Some(MidiEvent::PitchBend(8192)));

        let (maximum, _) = process(&[0xE0, 0x7F, 0x7F], None, None);
        assert_eq!(maximum, Some(MidiEvent::PitchBend(16383)));
    }

    #[test]
    fn pitch_bend_does_not_swap_the_lsb_and_msb_bytes() {
        // An asymmetric input: LSB and MSB round-trip through the same value under a swap bug
        // (0,0) and (127,127) above are symmetric under a swap and would not catch this.
        // LSB=0x7F, MSB=0x00 -> amount = (0 << 7) | 0x7F = 127, not 16256.
        let (event, _) = process(&[0xE0, 0x7F, 0x00], None, None);
        assert_eq!(event, Some(MidiEvent::PitchBend(127)));
    }

    #[test]
    fn control_change_maps_a_supported_cc_number() {
        let (event, _) = process(&[0xB0, 1, 100], None, None);
        assert_eq!(event, Some(MidiEvent::ControlChange(CC::ModWheel(100))));
    }

    #[test]
    fn control_change_with_an_unsupported_cc_number_produces_no_event() {
        let (event, _) = process(&[0xB0, 2, 100], None, None);
        assert_eq!(event, None);
    }

    #[test]
    fn program_change_reports_the_program_number() {
        let (event, _) = process(&[0xC0, 5], None, None);
        assert_eq!(event, Some(MidiEvent::ProgramChange(5)));
    }

    #[test]
    fn channel_pressure_reports_the_pressure_value() {
        let (event, _) = process(&[0xD0, 80], None, None);
        assert_eq!(event, Some(MidiEvent::ChannelPressure(80)));
    }

    #[test]
    fn clock_stop_and_reset_produce_their_events_in_omni_mode() {
        let (clock, _) = process(&[0xF8], None, None);
        assert_eq!(clock, Some(MidiEvent::Clock));

        let (stop, _) = process(&[0xFC], None, None);
        assert_eq!(stop, Some(MidiEvent::Stop));

        let (reset, _) = process(&[0xFF], None, None);
        assert_eq!(reset, Some(MidiEvent::Reset));
    }

    /// Clock, Stop, and Reset are channel-less system messages (`CHANNEL_EXCEPTION_MESSAGES`)
    /// and must reach the synth even when the current channel filter is set to a specific
    /// channel that doesn't match their derived pseudo-channel, unlike a channel message such
    /// as Note On (see `non_matching_channel_filter_rejects_the_message_and_state`).
    #[test]
    fn clock_stop_and_reset_bypass_a_non_matching_channel_filter() {
        let (clock, _) = process(&[0xF8], Some(1), None);
        assert_eq!(clock, Some(MidiEvent::Clock));

        let (stop, _) = process(&[0xFC], Some(1), None);
        assert_eq!(stop, Some(MidiEvent::Stop));

        let (reset, _) = process(&[0xFF], Some(1), None);
        assert_eq!(reset, Some(MidiEvent::Reset));
    }

    #[test]
    fn message_type_from_status_byte_returns_correct_status_for_note_on_0_channel() {
        let status_byte = 0x90;
        let expected_result = Status::NoteOn;
        let result = message_status_from_status_byte(status_byte);
        assert_eq!(result, expected_result);
    }

    #[test]
    fn message_type_from_status_byte_returns_correct_status_for_note_on_with_a_channel() {
        let status_byte = 0x9A;
        let expected_result = Status::NoteOn;
        let result = message_status_from_status_byte(status_byte);
        assert_eq!(result, expected_result);
    }

    #[test]
    fn message_type_from_status_byte_returns_correct_status_for_control_change() {
        let status_byte = 0xB3;
        let expected_result = Status::ControlChange;
        let result = message_status_from_status_byte(status_byte);
        assert_eq!(result, expected_result);
    }

    #[test]
    fn message_type_from_status_byte_returns_correct_status_for_unknown() {
        let status_byte = 0x70; // Unknown/invalid status byte
        let expected_result = Status::Unknown;
        let result = message_status_from_status_byte(status_byte);
        assert_eq!(result, expected_result);
    }

    #[test]
    fn message_type_from_status_byte_correctly_returns_unknown_from_zero_status_byte() {
        let status_byte = 0x00;
        let expected_result = Status::Unknown;
        let result = message_status_from_status_byte(status_byte);
        assert_eq!(result, expected_result);
    }

    #[test]
    fn message_type_from_status_byte_correctly_returns_unknown_from_max_status_byte() {
        let status_byte = 0xFF;
        let expected_result = Status::Reset;
        let result = message_status_from_status_byte(status_byte);
        assert_eq!(result, expected_result);
    }

    // --- effects-channel routing ---------------------------------------------------------------
    // Status nibble 0xB0 | n selects CC channel n+1 (0xB0 -> ch 1, 0xB1 -> ch 2, ...); 0x90 | n
    // likewise for Note On. Effects CC number 1 maps to FxCC::SaturationEnabled; input CC number
    // 1 maps to CC::ModWheel.

    #[test]
    fn cc_on_the_effects_channel_becomes_an_effects_control_change() {
        // input on channel 1, effects on channel 2, CC message on channel 2
        let (event, _) = process_with_channels(&[0xB1, 1, 100], Some(1), Some(2), None);
        assert_eq!(
            event,
            Some(MidiEvent::EffectsControlChange(FxCC::SaturationEnabled(
                100
            )))
        );
    }

    #[test]
    fn cc_on_the_input_channel_stays_an_input_control_change_when_an_effects_channel_is_set() {
        let (event, _) = process_with_channels(&[0xB0, 1, 100], Some(1), Some(2), None);
        assert_eq!(event, Some(MidiEvent::ControlChange(CC::ModWheel(100))));
    }

    #[test]
    fn non_cc_messages_on_the_effects_channel_are_dropped() {
        // Note On on the effects channel (2) must not play a note or mutate note state — the
        // effects channel carries CC only.
        let (event, note) = process_with_channels(&[0x91, 60, 100], Some(1), Some(2), Some(40));
        assert_eq!(event, None, "the effects channel carries CC only");
        assert_eq!(
            note,
            Some(40),
            "an effects-channel note message must not touch note state"
        );
    }

    #[test]
    fn an_unset_effects_channel_routes_every_cc_to_the_input_path() {
        // Omni input, no effects channel: a CC on any channel is an input CC.
        let (event, _) = process_with_channels(&[0xB4, 1, 100], None, None, None);
        assert_eq!(event, Some(MidiEvent::ControlChange(CC::ModWheel(100))));
    }

    #[test]
    fn omni_input_carves_the_effects_channel_out_for_cc() {
        // Omni input + effects channel 3: CC on 3 -> effects, CC on any other channel -> input.
        let (on_effects, _) = process_with_channels(&[0xB2, 1, 100], None, Some(3), None);
        assert_eq!(
            on_effects,
            Some(MidiEvent::EffectsControlChange(FxCC::SaturationEnabled(
                100
            )))
        );

        let (elsewhere, _) = process_with_channels(&[0xB4, 1, 100], None, Some(3), None);
        assert_eq!(elsewhere, Some(MidiEvent::ControlChange(CC::ModWheel(100))));
    }

    #[test]
    fn effects_channel_equal_to_the_input_channel_falls_back_to_input_cc() {
        // A collision means the input filter wins, so normal parameter control keeps working.
        let (event, _) = process_with_channels(&[0xB2, 1, 100], Some(3), Some(3), None);
        assert_eq!(event, Some(MidiEvent::ControlChange(CC::ModWheel(100))));
    }

    #[test]
    fn effects_channel_equal_to_the_input_channel_still_plays_notes() {
        let (event, note) = process_with_channels(&[0x92, 60, 100], Some(3), Some(3), None);
        assert_eq!(event, Some(MidiEvent::NoteOn(60, 100)));
        assert_eq!(note, Some(60));
    }

    #[test]
    fn an_unmapped_cc_number_on_the_effects_channel_produces_no_event() {
        // CC 6 is a block separator in the effects CC table (get_supported_effects_cc_from_cc_number
        // returns None) — the symmetric case to a non-CC message on the effects channel.
        let (event, _) = process_with_channels(&[0xB1, 6, 100], Some(1), Some(2), None);
        assert_eq!(event, None);

        let (out_of_range, _) = process_with_channels(&[0xB1, 120, 100], Some(1), Some(2), None);
        assert_eq!(out_of_range, None);
    }

    // 0xF8/0xFC/0xFF derive to pseudo-channels 9/13/16 via channel_from_status_byte. These
    // system-realtime messages must still reach the synth even when the effects channel is set to
    // the matching number — regression: they were classified onto the CC-only effects path and
    // dropped.
    #[test]
    fn clock_stop_and_reset_survive_an_effects_channel_set_to_their_derived_pseudo_channels() {
        let (clock, _) = process_with_channels(&[0xF8], None, Some(9), None);
        assert_eq!(clock, Some(MidiEvent::Clock));

        let (stop, _) = process_with_channels(&[0xFC], None, Some(13), None);
        assert_eq!(stop, Some(MidiEvent::Stop));

        let (reset, _) = process_with_channels(&[0xFF], None, Some(16), None);
        assert_eq!(reset, Some(MidiEvent::Reset));

        // ...and also with an explicit, non-matching input channel.
        let (clock_explicit, _) = process_with_channels(&[0xF8], Some(1), Some(9), None);
        assert_eq!(clock_explicit, Some(MidiEvent::Clock));
    }
}
