use crate::AccidentalSynth;
use crate::ui::constants::AUDIO_DEVICE_CHANNEL_NULL_VALUE;
use accsyn_core::audio_events::AudioDeviceUpdateEvents;
use accsyn_core::synth_events::SynthesizerUpdateEvents;
use accsyn_core::ui_events::UIUpdates;
use accsyn_midi::MidiDeviceUpdateEvents;
use crossbeam_channel::Sender;
use slint::Weak;

/// Parses a device-channel selection string from the settings UI into a channel index, falling
/// back to [`AUDIO_DEVICE_CHANNEL_NULL_VALUE`] (a disabled channel) when the string is empty or
/// not a bare integer. `str::parse` rejects surrounding whitespace, so `" 2 "` also falls back.
fn parse_audio_channel_selection(raw: &str) -> i32 {
    raw.parse::<i32>()
        .unwrap_or(AUDIO_DEVICE_CHANNEL_NULL_VALUE)
}

pub fn callback_midi_input_channel_changed(
    ui_weak: &Weak<AccidentalSynth>,
    midi_update_sender: Sender<MidiDeviceUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_midi_input_channel_changed(move |channel| {
            log::trace!(target: "ui::settings", "callback_midi_input_channel_changed(): Sending MidiDeviceUpdateEvents::UIMidiInputChannelIndex : {channel}");
            midi_update_sender.send(MidiDeviceUpdateEvents::UIMidiInputChannelIndex(channel.to_string())).expect(
                "callback_midi_input_port_changed(): Could not send new midi port name update to the midi module. \
                Exiting. ",
            );
        });
    }
}

pub fn callback_midi_effects_channel_changed(
    ui_weak: &Weak<AccidentalSynth>,
    midi_update_sender: Sender<MidiDeviceUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_midi_effects_channel_changed(move |channel| {
            log::trace!(target: "ui::settings", "callback_midi_effects_channel_changed(): Sending \
            MidiDeviceUpdateEvents::UIMidiEffectsChannelIndex : {channel}");
            midi_update_sender.send(MidiDeviceUpdateEvents::UIMidiEffectsChannelIndex(channel.to_string())).expect(
                "callback_midi_effects_port_changed(): Could not send new midi effects port name update to the midi \
                module. Exiting. ",
            );
        });
    }
}

pub fn callback_midi_input_port_changed(
    ui_weak: &Weak<AccidentalSynth>,
    midi_update_sender: Sender<MidiDeviceUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_midi_input_port_changed(move |port|{
            log::trace!(target: "ui::settings", "callback_midi_input_port_changed(): Sending MidiDeviceUpdateEvents::UIMidiInputPort : {port}");
            midi_update_sender.send(MidiDeviceUpdateEvents::UIMidiInputPort(port.to_string())).expect(
                "callback_midi_input_port_changed(): Could not send new midi port name update to the midi module. \
                Exiting. ",
            );
        });
    }
}

pub fn callback_audio_output_device_changed(
    ui_weak: &Weak<AccidentalSynth>,
    audio_output_device_sender: Sender<AudioDeviceUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_audio_output_device_changed(move |device| {
            log::trace!(target: "ui::settings", "callback_audio_output_device_changed(): Sending AudioDeviceUpdateEvents::UIOutputDevice : {device}");
            audio_output_device_sender.send(AudioDeviceUpdateEvents::UIOutputDevice(device.to_string())).expect(
                "callback_audio_output_device_changed(): Could not send new audio output device update to the audio module.Exiting.",
            );
        });
    }
}

pub fn callback_audio_output_left_channel_changed(
    ui_weak: &Weak<AccidentalSynth>,
    audio_output_device_sender: Sender<AudioDeviceUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_audio_output_left_channel_changed(move |channel| {
            let channel_number = parse_audio_channel_selection(&channel);
            log::trace!(target: "ui::settings", "callback_audio_output_left_channel_changed(): Sending AudioDeviceUpdateEvents::UIOutputDeviceLeftChannel : {channel_number}");
            audio_output_device_sender.send(AudioDeviceUpdateEvents::UIOutputDeviceLeftChannel(channel_number)).expect(
                "callback_audio_output_device_changed(): Could not send new audio output device update to the audio module.Exiting.",
            );
        });
    }
}

pub fn callback_audio_output_right_channel_changed(
    ui_weak: &Weak<AccidentalSynth>,
    audio_output_device_sender: Sender<AudioDeviceUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_audio_output_right_channel_changed(move |channel| {
            let channel_number = parse_audio_channel_selection(&channel);
            log::trace!(target: "ui::settings", "callback_audio_output_right_channel_changed(): Sending AudioDeviceUpdateEvents::UIOutputDeviceRightChannel : {channel_number}");
            audio_output_device_sender.send(AudioDeviceUpdateEvents::UIOutputDeviceRightChannel(channel_number))
                .expect(
                "callback_audio_output_device_changed(): Could not send new audio output device update to the audio module.Exiting.",
            );
        });
    }
}

pub fn callback_audio_sample_rate_changed(
    ui_weak: &Weak<AccidentalSynth>,
    audio_output_device_sender: Sender<AudioDeviceUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_audio_sample_rate_changed(move |rate| {
            log::trace!(target: "ui::settings", "callback_audio_sample_rate_changed(): Sending AudioDeviceUpdateEvents::SampleRateChanged : {rate}");
            audio_output_device_sender
                .send(AudioDeviceUpdateEvents::SampleRateChanged(String::from(rate))).expect("callback_audio_output_device_changed(): Could not send new audio sample  rate update to the audio module.Exiting.");
        });
    }
}

pub fn callback_audio_buffer_size_changed(
    ui_weak: &Weak<AccidentalSynth>,
    audio_output_device_sender: Sender<AudioDeviceUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_audio_buffer_size_changed(move |size| {
            log::trace!(target: "ui::settings", "callback_audio_buffer_size_changed(): Sending AudioDeviceUpdateEvents::BufferSizeChanged : {size}");
            audio_output_device_sender
                .send(AudioDeviceUpdateEvents::BufferSizeChanged(String::from(size))).expect("callback_audio_output_device_changed(): Could not send new audio buffer size update to the audio module.Exiting.");
        });
    }
}

pub fn callback_patch_changed(
    ui_weak: &Weak<AccidentalSynth>,
    synthesizer_update_sender: Sender<SynthesizerUpdateEvents>,
    ui_update_sender: Sender<UIUpdates>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_patch_changed(move |patch_index| {
            log::trace!(target: "ui::settings", "callback_patch_changed(): Sending SynthesizerUpdateEvents::PatchChanged : {patch_index}");
            synthesizer_update_sender.send(SynthesizerUpdateEvents::PatchChanged(patch_index)).expect(
                "callback_preset_changed(): Could not send new preset update to the audio module. Exiting.",
            );
            log::trace!(target: "ui::settings", "callback_patch_changed(): Sending UIUpdates::Patches : {patch_index}");
            ui_update_sender.send(UIUpdates::Patches(patch_index)).expect(
                "callback_preset_changed(): Could not send preset UI update. Exiting.",
            );
        });
    }
}

pub fn callback_patch_saved(
    ui_weak: &Weak<AccidentalSynth>,
    synthesizer_update_sender: Sender<SynthesizerUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_patch_saved(move |patch_name| {
            log::trace!(target: "ui::settings", "callback_patch_saved(): Sending SynthesizerUpdateEvents::PatchSaved : {patch_name}");
            synthesizer_update_sender.send(SynthesizerUpdateEvents::PatchSaved(patch_name.trim().to_string())).expect(
                "callback_preset_changed(): Could not send saved preset update to the synthesizer module. Exiting.",
            );
        });
    }
}

pub fn callback_patch_deleted(
    ui_weak: &Weak<AccidentalSynth>,
    synthesizer_update_sender: Sender<SynthesizerUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_patch_deleted(move |patch_name| {
            log::trace!(target: "ui::settings", "callback_patch_deleted(): Sending SynthesizerUpdateEvents::PatchDeleted : {patch_name}");
            synthesizer_update_sender.send(SynthesizerUpdateEvents::PatchDeleted(patch_name.to_string())).expect(
                "callback_preset_changed(): Could not send deleted preset update to the synthesizer module. Exiting.",
            );
        });
    }
}

pub fn callback_clock_source_changed(
    ui_weak: &Weak<AccidentalSynth>,
    synthesizer_update_sender: Sender<SynthesizerUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_clock_source_changed(move |is_midi| {
            log::trace!(target: "ui::settings", "callback_clock_mode_changed(): Sending SynthesizerUpdateEvents::ClockModeisMidi: {is_midi}");
            synthesizer_update_sender.send(SynthesizerUpdateEvents::ClockSourceMidi(is_midi)).expect(
                "callback_preset_changed(): Could not send clock source update to the synthesizer module. Exiting.",
            );
        });
    }
}

pub fn callback_internal_bpm_changed(
    ui_weak: &Weak<AccidentalSynth>,
    synthesizer_update_sender: Sender<SynthesizerUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_internal_bpm_changed(move |bpm| {
            log::trace!(target: "ui::settings", "callback_internal_bpm_changed(): Sending \
            SynthesizerUpdateEvents::InternalClockBPM : {bpm}");
            synthesizer_update_sender.send(SynthesizerUpdateEvents::InternalClockBPM(bpm)).expect(
                "callback_internal_bpm_changed(): Could not send internal clock bpm update to the synthesizer module. \
                Exiting.",
            );
        });
    }
}

pub fn callback_polarity_flipped(
    ui_weak: &Weak<AccidentalSynth>,
    synthesizer_update_sender: Sender<SynthesizerUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_polarity_flipped(move |is_flipped| {
            log::trace!(target: "ui::settings", "callback_polarity_flipped(): Sending \
            SynthesizerUpdateEvents::PolarityFlipped : {is_flipped}");
            synthesizer_update_sender
                .send(SynthesizerUpdateEvents::PolarityFlipped(is_flipped))
                .expect(
                    "callback_polarity_flipped(): Could not send new \
            polarity state to the synthesizer module. Exiting.",
                );
        });
    }
}

pub fn callback_output_soft_clip_enabled(
    ui_weak: &Weak<AccidentalSynth>,
    synthesizer_update_sender: Sender<SynthesizerUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_soft_clip_enabled(move |is_enabled| {
            log::trace!(target: "ui::settings", "callback_output_soft_clip_enabled(): Sending \
            SynthesizerUpdateEvents::SoftClipFlipped : {is_enabled:#?}");
            synthesizer_update_sender
                .send(SynthesizerUpdateEvents::SoftClipEnabled(is_enabled))
                .expect(
                    "callback_output_soft_clip_enabled(): Could not send new \
            output soft clipping state to the synthesizer module. Exiting.",
                );
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_audio_channel_selection_accepts_bare_integers() {
        assert_eq!(parse_audio_channel_selection("0"), 0);
        assert_eq!(parse_audio_channel_selection("3"), 3);
        assert_eq!(parse_audio_channel_selection("31"), 31);
    }

    #[test]
    fn parse_audio_channel_selection_falls_back_on_empty_string() {
        assert_eq!(
            parse_audio_channel_selection(""),
            AUDIO_DEVICE_CHANNEL_NULL_VALUE
        );
    }

    #[test]
    fn parse_audio_channel_selection_falls_back_on_non_numeric_string() {
        assert_eq!(
            parse_audio_channel_selection("left"),
            AUDIO_DEVICE_CHANNEL_NULL_VALUE
        );
    }

    #[test]
    fn parse_audio_channel_selection_falls_back_on_surrounding_whitespace() {
        // `str::parse` rejects leading/trailing whitespace — pinned so a future trim() isn't
        // added without a matching decision about what a padded value should mean.
        assert_eq!(
            parse_audio_channel_selection(" 2 "),
            AUDIO_DEVICE_CHANNEL_NULL_VALUE
        );
    }

    #[test]
    fn parse_audio_channel_selection_passes_through_the_null_sentinel() {
        assert_eq!(
            parse_audio_channel_selection(&AUDIO_DEVICE_CHANNEL_NULL_VALUE.to_string()),
            AUDIO_DEVICE_CHANNEL_NULL_VALUE
        );
    }
}
