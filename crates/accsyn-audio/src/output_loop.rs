use crate::sample_convert::SampleConvert;
use crate::{AudioError, OutputChannels, OutputDevice, sample_format_from_supported_bit_depth};
use accsyn_core::audio_events::OutputStreamParameters;
use anyhow::anyhow;
use coreaudio::audio_unit::audio_format::LinearPcmFlags;
use coreaudio::audio_unit::macos_helpers::{
    audio_unit_from_device_id_uninitialized, get_supported_physical_stream_formats,
    set_device_physical_stream_format, set_device_sample_rate,
};
use coreaudio::audio_unit::render_callback::data;
use coreaudio::audio_unit::{
    AudioUnit, Element, SampleFormat, Scope, StreamFormat, render_callback,
};
use coreaudio_sys::kAudioDevicePropertyBufferFrameSize;
use rtrb::Consumer;
use std::sync::Arc;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering::Relaxed;

#[inline]
fn render_output_frames<T: SampleConvert>(
    output_buffer: &mut [T],
    sample_buffer: &mut Consumer<f32>,
    requested_sample_count: usize,
    channels_per_frame: usize,
    left_channel_index: i32,
    right_channel_index: i32,
    buffer_dropout_counter: &AtomicU32,
) {
    let Ok(samples) = sample_buffer.read_chunk(requested_sample_count) else {
        // The buffer CoreAudio hands us has unspecified contents; write silence rather than replaying
        // whatever it held (heard as a buzz or stutter).
        for slot in output_buffer.iter_mut() {
            *slot = T::from_f32_sample(0.0);
        }
        let _ = buffer_dropout_counter.fetch_add(1, Relaxed);
        return;
    };
    let mut samples = samples.into_iter();

    // Allow usize cast sign loss: channel indices are small positive values (0-7 typical, 0-31 max)
    // Right channel check guards against -1 (disabled), the left channel is never negative
    #[allow(clippy::cast_sign_loss)]
    for frame in output_buffer.chunks_mut(channels_per_frame) {
        frame.iter_mut().enumerate().for_each(|(index, slot)| {
            // Index is generate by `enumerate` and can not be negative and it's size is bounded by the physical
            // number of ports an audio interface can present which will not exceed i32::MAX
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_possible_wrap,
                clippy::cast_sign_loss
            )]
            if index as i32 == left_channel_index || index as i32 == right_channel_index {
                *slot = T::from_f32_sample(samples.next().unwrap_or_default());
            } else {
                *slot = T::from_f32_sample(0.0);
            }
        });
    }
}

fn create_render_callback<T>(
    output_channels: Arc<OutputChannels>,
    mut sample_buffer: Consumer<f32>,
    number_of_channels: u32,
    buffer_dropout_counter: Arc<AtomicU32>,
) -> impl FnMut(render_callback::Args<data::Interleaved<T>>) -> Result<(), ()> + 'static
where
    T: SampleConvert,
    data::Interleaved<T>: data::Data,
{
    move |args: render_callback::Args<data::Interleaved<T>>| {
        render_output_frames(
            args.data.buffer,
            &mut sample_buffer,
            args.num_frames * 2,
            number_of_channels as usize,
            output_channels.left.load(Relaxed),
            output_channels.right.load(Relaxed),
            &buffer_dropout_counter,
        );

        Ok(())
    }
}

pub fn start_main_audio_output_loop(
    output_stream_parameters: &OutputStreamParameters,
    output_device: &OutputDevice,
    output_channels: &Arc<OutputChannels>,
    sample_buffer: Consumer<f32>,
    buffer_dropout_counter: Arc<AtomicU32>,
) -> anyhow::Result<AudioUnit> {
    log::info!(
        target: "audio::loop",
        "Setting up audio output loop with the device: {}, sample rate: {} Hz, buffer size: {} samples, channels: {}",
        output_device.name,
        output_stream_parameters.sample_rate.load(Relaxed),
        output_stream_parameters.buffer_size.load(Relaxed),
        output_stream_parameters.channel_count.load(Relaxed)
    );

    let number_of_channels = output_stream_parameters.channel_count.load(Relaxed);
    if number_of_channels == 0 {
        return Err(anyhow!(AudioError::NoAudioOutputChannels));
    }
    let output_channels_thread = output_channels.clone();
    let sample_rate = f64::from(output_stream_parameters.sample_rate.load(Relaxed));
    let buffer_size = output_stream_parameters.buffer_size.load(Relaxed);

    log::debug!(target: "audio::loop", "Setting sample rate to: {sample_rate}");
    set_device_sample_rate(output_device.id, sample_rate)?;

    log::debug!(target: "audio::loop", "Create uninitialized audio unit from device id: {}", output_device.id);
    let mut output_audio_unit = audio_unit_from_device_id_uninitialized(output_device.id, false)?;

    log::debug!(target: "audio::loop", "Setting buffer frame size: {buffer_size}");
    output_audio_unit.set_property(
        kAudioDevicePropertyBufferFrameSize,
        Scope::Output,
        Element::Output,
        Some(&buffer_size),
    )?;

    let supported_formats = get_supported_physical_stream_formats(output_device.id)?;

    log::debug!(target: "audio::loop", "Device reports {} supported physical stream formats", supported_formats.len());

    let physical_format = supported_formats
        .iter()
        .find(|desc| {
            sample_rate >= desc.mSampleRateRange.mMinimum
                && sample_rate <= desc.mSampleRateRange.mMaximum
                && desc.mFormat.mChannelsPerFrame == u32::from(number_of_channels)
        })
        .map(|desc| desc.mFormat)
        .ok_or_else(|| anyhow!(AudioError::NoMatchingAudioStreamFormat))?;

    let supported_bit_depth = physical_format.mBitsPerChannel;
    let supported_flags = physical_format.mFormatFlags;
    let supported_channels = physical_format.mChannelsPerFrame;

    log::debug!(target: "audio::loop", "Setting physical device side stream format: {physical_format:?}");
    set_device_physical_stream_format(output_device.id, physical_format)?;

    let Ok(sample_format) = sample_format_from_supported_bit_depth(supported_bit_depth) else {
        return Err(anyhow!(AudioError::BitDepthNotSupported(
            supported_bit_depth
        )));
    };

    let client_format = StreamFormat {
        sample_rate,
        sample_format,
        flags: LinearPcmFlags::from_bits_truncate(supported_flags),
        channels: supported_channels,
    };

    log::debug!(target: "audio::loop", "Setting audio unit client stream format to: {client_format:?}");
    output_audio_unit.set_stream_format(client_format, Scope::Input, Element::Output)?;

    log::info!(target: "audio::loop", "Starting Render (Output) Callback for Audio Unit");

    match sample_format {
        SampleFormat::F32 => {
            output_audio_unit.set_render_callback(create_render_callback::<f32>(
                output_channels_thread,
                sample_buffer,
                number_of_channels.into(),
                buffer_dropout_counter,
            ))?;
        }
        SampleFormat::I32 => {
            output_audio_unit.set_render_callback(create_render_callback::<i32>(
                output_channels_thread,
                sample_buffer,
                number_of_channels.into(),
                buffer_dropout_counter,
            ))?;
        }
        SampleFormat::I16 => {
            output_audio_unit.set_render_callback(create_render_callback::<i16>(
                output_channels_thread,
                sample_buffer,
                number_of_channels.into(),
                buffer_dropout_counter,
            ))?;
        }
        SampleFormat::I8 => output_audio_unit.set_render_callback(create_render_callback::<i8>(
            output_channels_thread,
            sample_buffer,
            number_of_channels.into(),
            buffer_dropout_counter,
        ))?,
        SampleFormat::I24 => {
            // 24bit integers are actually packed into high-aligned 32bit integers, so i24 will throw an error with
            // the render callback complaining of an invalid sample format.
            return Err(anyhow!(AudioError::BitDepthNotSupported(
                supported_bit_depth
            )));
        }
    }

    log::debug!(target: "audio::loop", "start_main_audio_output_loop(): Initializing the audio unit.");
    output_audio_unit.initialize()?;

    log::debug!(target: "audio::loop", "start_main_audio_output_loop(): Starting the audio unit");
    output_audio_unit.start()?;

    log::info!(target: "audio::loop", "start_main_audio_output_loop(): Main audio loop initialized and started.");

    Ok(output_audio_unit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use accsyn_core::defaults::Defaults;
    use accsyn_core::math::f32s_are_equal;
    use rtrb::RingBuffer;

    /// A ring-buffer consumer pre-loaded with `samples`. The paired producer is returned so the
    /// ring buffer stays alive for the length of the test.
    fn consumer_loaded_with(samples: &[f32]) -> (rtrb::Producer<f32>, Consumer<f32>) {
        let (mut producer, consumer) = RingBuffer::<f32>::new(samples.len().max(1));
        for &sample in samples {
            producer.push(sample).expect("test ring buffer capacity");
        }
        (producer, consumer)
    }

    fn traces_are_equal(actual: &[f32], expected: &[f32]) -> bool {
        actual.len() == expected.len()
            && actual
                .iter()
                .zip(expected)
                .all(|(a, e)| f32s_are_equal(*a, *e))
    }

    #[test]
    fn render_output_frames_interleaves_stereo_into_channels_zero_and_one() {
        let (_producer, mut consumer) = consumer_loaded_with(&[0.1, 0.2, 0.3, 0.4]);
        let counter = AtomicU32::new(0);
        let mut output = [0.0_f32; 4];

        render_output_frames(&mut output, &mut consumer, 4, 2, 0, 1, &counter);

        assert!(
            traces_are_equal(&output, &[0.1, 0.2, 0.3, 0.4]),
            "got {output:?}"
        );
        assert_eq!(counter.load(Relaxed), 0);
    }

    #[test]
    fn render_output_frames_routes_to_non_adjacent_channels_and_silences_the_rest() {
        // 4 channels per frame, audio on channels 0 and 2.
        let (_producer, mut consumer) = consumer_loaded_with(&[0.5, 0.6, 0.7, 0.8]);
        let counter = AtomicU32::new(0);
        let mut output = [9.0_f32; 8];

        render_output_frames(&mut output, &mut consumer, 4, 4, 0, 2, &counter);

        assert!(
            traces_are_equal(&output, &[0.5, 0.0, 0.6, 0.0, 0.7, 0.0, 0.8, 0.0]),
            "got {output:?}"
        );
    }

    #[test]
    fn render_output_frames_with_right_channel_disabled_routes_a_single_channel() {
        let (_producer, mut consumer) = consumer_loaded_with(&[0.1, 0.2, 0.3, 0.4, 0.5, 0.6]);
        let counter = AtomicU32::new(0);
        let mut output = [9.0_f32; 6];

        render_output_frames(
            &mut output,
            &mut consumer,
            6,
            2,
            0,
            Defaults::OUTPUT_CHANNEL_DISABLED_VALUE,
            &counter,
        );

        // One sample consumed per frame (channel 0 only); channel 1 is silenced every frame.
        assert!(
            traces_are_equal(&output, &[0.1, 0.0, 0.2, 0.0, 0.3, 0.0]),
            "got {output:?}"
        );
    }

    #[test]
    fn render_output_frames_zeroes_every_slot_when_no_channel_index_matches() {
        let (_producer, mut consumer) = consumer_loaded_with(&[0.1, 0.2, 0.3, 0.4]);
        let counter = AtomicU32::new(0);
        let mut output = [9.0_f32; 4];

        render_output_frames(&mut output, &mut consumer, 4, 2, 5, 6, &counter);

        assert!(traces_are_equal(&output, &[0.0; 4]), "got {output:?}");
        assert_eq!(counter.load(Relaxed), 0);
    }

    #[test]
    fn render_output_frames_on_underrun_increments_counter_and_writes_silence() {
        let (_producer, mut consumer) = RingBuffer::<f32>::new(4);
        let counter = AtomicU32::new(0);
        let mut output = [9.0_f32; 4];

        render_output_frames(&mut output, &mut consumer, 4, 2, 0, 1, &counter);

        assert!(
            traces_are_equal(&output, &[0.0; 4]),
            "buffer must be silenced on underrun, got {output:?}"
        );
        assert_eq!(counter.load(Relaxed), 1);
    }

    #[test]
    fn render_output_frames_fills_silence_when_samples_run_out_mid_buffer() {
        let (_producer, mut consumer) = consumer_loaded_with(&[0.1, 0.2]);
        let counter = AtomicU32::new(0);
        let mut output = [9.0_f32; 4];

        // Only 2 samples available for a 2-frame stereo buffer that wants 4.
        render_output_frames(&mut output, &mut consumer, 2, 2, 0, 1, &counter);

        assert!(
            traces_are_equal(&output, &[0.1, 0.2, 0.0, 0.0]),
            "got {output:?}"
        );
        assert_eq!(counter.load(Relaxed), 0);
    }

    #[test]
    fn render_output_frames_applies_sample_conversion_for_non_f32_types() {
        let (_producer, mut consumer) = consumer_loaded_with(&[1.0, -1.0]);
        let counter = AtomicU32::new(0);
        let mut output = [0_i16; 2];

        render_output_frames(&mut output, &mut consumer, 2, 2, 0, 1, &counter);

        // f32 full-scale maps to i16 full-scale via SampleConvert.
        assert_eq!(output, [32767_i16, -32767_i16]);
    }
}
