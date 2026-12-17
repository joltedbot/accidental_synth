use crate::constants::{
    COREAUDIO_DEVICE_LIST_UPDATE_REST_PERIOD_IN_MS, USER_CHANNEL_TO_CHANNEL_INDEX_OFFSET,
};
use crate::device_monitor::get_audio_device_list;
use crate::{OutputChannels, start_main_audio_loop_with_new_device};
use accsyn_core::audio_events::{AudioDeviceUpdateEvents, OutputStreamParameters};
use accsyn_core::defaults::Defaults;
use accsyn_core::ui_events::UIUpdates;
use coreaudio::audio_unit::AudioUnit;
use crossbeam_channel::{Receiver, Sender, select};
use rtrb::Producer;
use std::sync::Arc;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering::Relaxed;
use std::thread;
use std::time::Duration;

#[allow(clippy::too_many_lines)]
pub fn start_control_listener(
    output_stream_parameters: OutputStreamParameters,
    ui_update_sender: Sender<UIUpdates>,
    device_update_receiver: Receiver<AudioDeviceUpdateEvents>,
    device_rescan_receiver: Receiver<AudioDeviceUpdateEvents>,
    sample_producer_sender: Sender<Producer<f32>>,
    current_output_channels: Arc<OutputChannels>,
    buffer_dropout_counter: Arc<AtomicU32>,
) {
    log::debug!(target: "audio::control_listener",  "Starting the Audio Device Event listener thread");
    thread::spawn(move || {
        let mut audio_output_stream: Option<AudioUnit> = None;
        let mut current_output_device_name = String::new();

        let ui_update_sender = ui_update_sender.clone();
        let sample_producer_sender = sample_producer_sender.clone();

        log::debug!(target: "audio::control_listener", "Audio Device Event listener thread running");

        while let Some(update) =
            next_device_update(&device_update_receiver, &device_rescan_receiver)
        {
            log::trace!(target: "audio::control_listener",
                update:? = update;
                "Received UI update");

            match update {
                AudioDeviceUpdateEvents::OutputDeviceListChanged => {
                    log::debug!(
                        target: "audio::control",
                        "AudioDeviceEvent::OutputDeviceListChanged: The audio device list changed. Updating"
                    );

                    // Sleeping to give USB audio devices time to setting before requesting the new device list to
                    // prevent HAL issues or audio glitches.
                    thread::sleep(Duration::from_millis(
                        COREAUDIO_DEVICE_LIST_UPDATE_REST_PERIOD_IN_MS,
                    ));

                    let new_output_device_list = match get_audio_device_list() {
                        Ok(list) => list,
                        Err(e) => {
                            log::error!(target: "audio::control", "Failed to get audio device list from CoreAudio: {e}");
                            continue;
                        }
                    };

                    crate::send_audio_ui_update(
                        &ui_update_sender,
                        UIUpdates::AudioDeviceList(new_output_device_list.clone()),
                    );

                    if new_output_device_list.contains(&current_output_device_name) {
                        crate::update_ui_with_new_device_index(
                            &current_output_device_name,
                            &ui_update_sender,
                            &new_output_device_list,
                        );
                        continue;
                    }

                    log::warn!(
                        target: "audio::control",
                        "create_control_listener(): The current audio device {current_output_device_name} is not in the new list. {new_output_device_list:?} \
                    Getting the default device."
                    );

                    let new_output_device = crate::default_audio_output_device();

                    crate::update_device_properties(
                        &current_output_channels,
                        &mut current_output_device_name,
                        Option::from(&new_output_device),
                        &output_stream_parameters,
                    );

                    if let Some(mut audio_unit) = audio_output_stream {
                        let _ = audio_unit.stop();
                    }

                    audio_output_stream = start_main_audio_loop_with_new_device(
                        &output_stream_parameters.clone(),
                        new_output_device,
                        &current_output_channels,
                        &ui_update_sender,
                        &sample_producer_sender,
                        &buffer_dropout_counter,
                    );
                }
                AudioDeviceUpdateEvents::UIOutputDevice(name) => {
                    log::debug!(
                        target: "audio::control",
                        "AudioDeviceEvent::UIOutputDeviceUpdate: Received UI update for audio output device: {name}"
                    );

                    let mut new_output_device = crate::new_output_device_from_name(&name);

                    if new_output_device.is_none() {
                        log::error!(
                            target: "audio::control",
                            "create_control_listener(): Could not find audio output device: {name}. Using the default device"
                        );
                        new_output_device = crate::default_audio_output_device();
                    }

                    crate::update_device_properties(
                        &current_output_channels,
                        &mut current_output_device_name,
                        Option::from(&new_output_device),
                        &output_stream_parameters,
                    );

                    if let Some(mut audio_unit) = audio_output_stream {
                        let _ = audio_unit.stop();
                    }

                    audio_output_stream = start_main_audio_loop_with_new_device(
                        &output_stream_parameters.clone(),
                        new_output_device,
                        &current_output_channels,
                        &ui_update_sender,
                        &sample_producer_sender,
                        &buffer_dropout_counter,
                    );
                }
                AudioDeviceUpdateEvents::UIOutputDeviceLeftChannel(channel) => {
                    log::debug!(
                        target: "audio::control",
                        "AudioDeviceEvent::UIOutputDeviceLeftChannelUpdate: Received UI update for audio output device left channel: {channel}"
                    );

                    let left_channel_index = channel_index_from_user_channel(channel);
                    current_output_channels
                        .left
                        .store(left_channel_index, Relaxed);

                    crate::send_audio_ui_update(
                        &ui_update_sender,
                        UIUpdates::AudioDeviceChannelIndexes {
                            left: left_channel_index,
                            right: current_output_channels.right.load(Relaxed),
                        },
                    );
                }
                AudioDeviceUpdateEvents::UIOutputDeviceRightChannel(channel) => {
                    log::debug!(
                        target: "audio::control",
                        "AudioDeviceEvent::UIOutputDeviceRightChannelUpdate: Received UI update for audio output device right channel: {channel}"
                    );

                    let right_channel_index = channel_index_from_user_channel(channel);
                    current_output_channels
                        .right
                        .store(right_channel_index, Relaxed);

                    crate::send_audio_ui_update(
                        &ui_update_sender,
                        UIUpdates::AudioDeviceChannelIndexes {
                            left: current_output_channels.left.load(Relaxed),
                            right: right_channel_index,
                        },
                    );
                }
                AudioDeviceUpdateEvents::SampleRateChanged(sample_rate) => {
                    log::debug!(
                        target: "audio::control",
                        "AudioDeviceEvent::SampleRateChanged: Received UI update for audio output device sample rate: {sample_rate}"
                    );
                    let Some(numeric_sample_rate) =
                        parse_supported_value(&sample_rate, &Defaults::SUPPORTED_SAMPLE_RATES)
                    else {
                        log::error!(
                            target: "audio::control",
                            "AudioDeviceEvent::SampleRateChanged: Ignoring unsupported sample rate: {sample_rate}"
                        );
                        continue;
                    };
                    let previous_sample_rate = output_stream_parameters
                        .sample_rate
                        .swap(numeric_sample_rate, Relaxed);

                    let new_output_device =
                        crate::new_output_device_from_name(&current_output_device_name);

                    if let Some(mut audio_unit) = audio_output_stream {
                        let _ = audio_unit.stop();
                    }

                    audio_output_stream = start_main_audio_loop_with_new_device(
                        &output_stream_parameters.clone(),
                        new_output_device.clone(),
                        &current_output_channels,
                        &ui_update_sender,
                        &sample_producer_sender,
                        &buffer_dropout_counter,
                    );

                    // The device may reject a supported rate (e.g. 96 kHz on a 48 kHz-only device). Rather than
                    // leaving the app silent with the UI showing the rejected rate, restore the previous rate and
                    // restart; the restart sends the reverted rate's index, so the UI drop-down snaps back.
                    if audio_output_stream.is_none() && previous_sample_rate != numeric_sample_rate
                    {
                        log::error!(
                            target: "audio::control",
                            "AudioDeviceEvent::SampleRateChanged: Could not start audio at {numeric_sample_rate} Hz. \
                            Reverting to {previous_sample_rate} Hz"
                        );
                        output_stream_parameters
                            .sample_rate
                            .store(previous_sample_rate, Relaxed);

                        audio_output_stream = start_main_audio_loop_with_new_device(
                            &output_stream_parameters.clone(),
                            new_output_device,
                            &current_output_channels,
                            &ui_update_sender,
                            &sample_producer_sender,
                            &buffer_dropout_counter,
                        );
                    }
                }
                AudioDeviceUpdateEvents::BufferSizeChanged(buffer_size) => {
                    log::debug!(
                        target: "audio::control",
                        "AudioDeviceEvent::BufferSizeChanged: Received UI update for audio output device buffer size: {buffer_size}"
                    );

                    let Some(numeric_buffer_size) =
                        parse_supported_value(&buffer_size, &Defaults::SUPPORTED_BUFFER_SIZES)
                    else {
                        log::error!(
                            target: "audio::control",
                            "AudioDeviceEvent::BufferSizeChanged: Ignoring unsupported buffer size: {buffer_size}"
                        );
                        continue;
                    };
                    output_stream_parameters
                        .buffer_size
                        .store(numeric_buffer_size, Relaxed);

                    let new_output_device =
                        crate::new_output_device_from_name(&current_output_device_name);

                    if let Some(mut audio_unit) = audio_output_stream {
                        let _ = audio_unit.stop();
                    }

                    audio_output_stream = start_main_audio_loop_with_new_device(
                        &output_stream_parameters.clone(),
                        new_output_device,
                        &current_output_channels,
                        &ui_update_sender,
                        &sample_producer_sender,
                        &buffer_dropout_counter,
                    );
                }
            }
        }
    });
}

/// Waits for the next event on either the shared device-update channel or the dedicated rescan channel.
/// Returns `None` once either channel is disconnected, which ends the control listener.
fn next_device_update(
    device_update_receiver: &Receiver<AudioDeviceUpdateEvents>,
    device_rescan_receiver: &Receiver<AudioDeviceUpdateEvents>,
) -> Option<AudioDeviceUpdateEvents> {
    let update = select! {
        recv(device_update_receiver) -> update => update,
        recv(device_rescan_receiver) -> update => update,
    };

    match update {
        Ok(update) => Some(update),
        Err(error) => {
            log::debug!(target: "audio::control", "Device update channel disconnected, stopping the control listener: {error}");
            None
        }
    }
}

/// Converts a 1-based channel number from the UI into a 0-based channel index. Anything below the first
/// channel (including the UI's -1 "none" sentinel) maps to the disabled value, never to a lower negative.
fn channel_index_from_user_channel(channel: i32) -> i32 {
    if channel >= USER_CHANNEL_TO_CHANNEL_INDEX_OFFSET {
        channel - USER_CHANNEL_TO_CHANNEL_INDEX_OFFSET
    } else {
        Defaults::OUTPUT_CHANNEL_DISABLED_VALUE
    }
}

/// Parses a UI value and accepts it only if it is one of the `supported` values.
fn parse_supported_value(value: &str, supported: &[u32]) -> Option<u32> {
    value
        .parse::<u32>()
        .ok()
        .filter(|parsed| supported.contains(parsed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::{AUDIO_MESSAGE_SENDER_CAPACITY, DEVICE_RESCAN_CHANNEL_CAPACITY};
    use crossbeam_channel::bounded;

    #[test]
    fn next_device_update_delivers_a_rescan_while_the_shared_channel_is_full() {
        let (update_sender, update_receiver) = bounded(AUDIO_MESSAGE_SENDER_CAPACITY);
        let (rescan_sender, rescan_receiver) = bounded(DEVICE_RESCAN_CHANNEL_CAPACITY);

        for _ in 0..AUDIO_MESSAGE_SENDER_CAPACITY {
            update_sender
                .try_send(AudioDeviceUpdateEvents::BufferSizeChanged(String::from(
                    "256",
                )))
                .expect("shared channel has room");
        }
        assert!(update_sender.is_full());

        rescan_sender
            .try_send(AudioDeviceUpdateEvents::OutputDeviceListChanged)
            .expect("rescan channel has room");

        let delivered: Vec<AudioDeviceUpdateEvents> = (0..=AUDIO_MESSAGE_SENDER_CAPACITY)
            .filter_map(|_| next_device_update(&update_receiver, &rescan_receiver))
            .collect();

        let expected = 1;
        let rescans = delivered
            .iter()
            .filter(|update| matches!(update, AudioDeviceUpdateEvents::OutputDeviceListChanged))
            .count();
        assert_eq!(rescans, expected, "Expected: {expected}, got: {rescans}");
        assert_eq!(delivered.len(), AUDIO_MESSAGE_SENDER_CAPACITY + 1);
    }

    #[test]
    fn next_device_update_returns_none_when_the_shared_channel_disconnects() {
        let (update_sender, update_receiver) = bounded::<AudioDeviceUpdateEvents>(1);
        let (_rescan_sender, rescan_receiver) = bounded(DEVICE_RESCAN_CHANNEL_CAPACITY);
        drop(update_sender);

        assert!(next_device_update(&update_receiver, &rescan_receiver).is_none());
    }

    #[test]
    fn channel_index_from_user_channel_keeps_the_disabled_sentinel() {
        let expected = Defaults::OUTPUT_CHANNEL_DISABLED_VALUE;
        let result = channel_index_from_user_channel(-1);
        assert_eq!(result, expected, "Expected: {expected}, got: {result}");

        let result = channel_index_from_user_channel(0);
        assert_eq!(result, expected, "Expected: {expected}, got: {result}");
    }

    #[test]
    fn channel_index_from_user_channel_converts_one_based_channels() {
        let expected = 0;
        let result = channel_index_from_user_channel(1);
        assert_eq!(result, expected, "Expected: {expected}, got: {result}");

        let expected = 1;
        let result = channel_index_from_user_channel(2);
        assert_eq!(result, expected, "Expected: {expected}, got: {result}");
    }

    #[test]
    fn parse_supported_value_accepts_supported_values() {
        let expected = Some(48000);
        let result = parse_supported_value("48000", &Defaults::SUPPORTED_SAMPLE_RATES);
        assert_eq!(result, expected, "Expected: {expected:?}, got: {result:?}");

        let expected = Some(256);
        let result = parse_supported_value("256", &Defaults::SUPPORTED_BUFFER_SIZES);
        assert_eq!(result, expected, "Expected: {expected:?}, got: {result:?}");
    }

    #[test]
    fn parse_supported_value_rejects_non_numeric_input() {
        let result = parse_supported_value("fast", &Defaults::SUPPORTED_BUFFER_SIZES);
        assert_eq!(result, None, "Expected: None, got: {result:?}");
    }

    #[test]
    fn parse_supported_value_rejects_numeric_but_unsupported_input() {
        let result = parse_supported_value("4294967295", &Defaults::SUPPORTED_BUFFER_SIZES);
        assert_eq!(result, None, "Expected: None, got: {result:?}");

        let result = parse_supported_value("22050", &Defaults::SUPPORTED_SAMPLE_RATES);
        assert_eq!(result, None, "Expected: None, got: {result:?}");
    }
}
