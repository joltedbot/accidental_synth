use crate::constants::OSSSTATUS_NO_ERROR;
use accsyn_core::audio_events::AudioDeviceUpdateEvents;
use anyhow::{Result, anyhow};
use coreaudio_sys::{
    AudioObjectAddPropertyListener, AudioObjectID, AudioObjectPropertyAddress,
    AudioObjectRemovePropertyListener, OSStatus, kAudioHardwarePropertyDevices,
    kAudioObjectPropertyElementMain, kAudioObjectPropertyScopeGlobal, kAudioObjectSystemObject,
};

use coreaudio::audio_unit::Scope;
use coreaudio::audio_unit::macos_helpers::{
    get_audio_device_ids_for_scope, get_audio_device_supports_scope, get_device_name,
};
use crossbeam_channel::{Sender, TrySendError};
use std::ffi::c_void;
use std::ptr;

pub struct DeviceMonitor {
    rescan_sender: Sender<AudioDeviceUpdateEvents>,
    property_address: AudioObjectPropertyAddress,
    // Client data handed to CoreAudio: a pointer to a `Box::leak`ed `Sender` that is never freed, so no
    // registered or in-flight callback can ever see a dangling pointer. Created once and reused on retry,
    // so at most one `Sender` leaks per monitor. Kept as a raw pointer so `DeviceMonitor` stays
    // `!Send`/`!Sync`.
    client_data_ptr: Option<*mut c_void>,
    is_registered: bool,
}

impl DeviceMonitor {
    pub fn new(rescan_sender: Sender<AudioDeviceUpdateEvents>) -> Self {
        log::info!(target: "audio::device", "Constructing CoreAudio device monitor");
        Self {
            rescan_sender,
            property_address: AudioObjectPropertyAddress {
                mSelector: kAudioHardwarePropertyDevices,
                mScope: kAudioObjectPropertyScopeGlobal,
                mElement: kAudioObjectPropertyElementMain,
            },
            client_data_ptr: None,
            is_registered: false,
        }
    }

    pub fn run(&mut self) -> Result<()> {
        if self.is_registered {
            log::warn!(target: "audio::device", "CoreAudio device monitor is already running");
            return Ok(());
        }

        log::info!(target: "audio::device", "Starting CoreAudio device monitor");
        if !request_device_list_rescan(&self.rescan_sender) {
            log::debug!(target: "audio::device", "Device rescan receiver is gone; skipping the initial device list scan");
        }

        let client_data = *self.client_data_ptr.get_or_insert_with(|| {
            let leaked_sender: &'static Sender<AudioDeviceUpdateEvents> =
                Box::leak(Box::new(self.rescan_sender.clone()));
            ptr::from_ref(leaked_sender).cast::<c_void>().cast_mut()
        });

        // SAFETY: FFI call with no Rust-side alternative. `property_address` is a valid, initialised struct
        // that CoreAudio only reads for the duration of the call. `client_data` points at a leaked
        // `'static` `Sender`, so it stays valid for every callback CoreAudio may make, whenever it makes it.
        let status = unsafe {
            AudioObjectAddPropertyListener(
                kAudioObjectSystemObject,
                &raw const self.property_address,
                Some(device_listener_callback),
                client_data,
            )
        };

        if status != OSSSTATUS_NO_ERROR {
            return Err(anyhow!("Failed to add property listener: {status}"));
        }

        self.is_registered = true;
        Ok(())
    }

    pub fn stop(&mut self) -> Result<(), String> {
        let Some(client_data) = self.client_data_ptr.filter(|_| self.is_registered) else {
            return Ok(());
        };

        log::info!(target: "audio::device", "Stopping CoreAudio device monitor");

        // SAFETY: FFI call with no Rust-side alternative. The arguments match the registration made in
        // `run()`, so CoreAudio can find it. Nothing is freed here, whatever the outcome: the client data
        // is a leaked `'static` `Sender`, so a callback still running during or after removal stays valid.
        let status = unsafe {
            AudioObjectRemovePropertyListener(
                kAudioObjectSystemObject,
                &raw const self.property_address,
                Some(device_listener_callback),
                client_data,
            )
        };

        if status != OSSSTATUS_NO_ERROR {
            // The listener may still be registered; state is left as-is so a retry passes the same pointer.
            return Err(format!("Failed to remove property listener: {status}"));
        }

        self.is_registered = false;
        Ok(())
    }
}

impl Drop for DeviceMonitor {
    fn drop(&mut self) {
        if let Err(error) = self.stop() {
            log::error!(target: "audio::device", "Could not stop the CoreAudio device monitor: {error}");
        }
    }
}

/// Requests a device list rescan without ever blocking. A full channel means a rescan is already pending, so
/// the request is coalesced into it rather than lost. Returns `false` only if the receiver is gone. Does not
/// log, because it runs on `CoreAudio`'s HAL notification thread; callers on control threads log the result.
fn request_device_list_rescan(rescan_sender: &Sender<AudioDeviceUpdateEvents>) -> bool {
    !matches!(
        rescan_sender.try_send(AudioDeviceUpdateEvents::OutputDeviceListChanged),
        Err(TrySendError::Disconnected(_))
    )
}

extern "C" fn device_listener_callback(
    _in_object_id: AudioObjectID,
    _in_number_addresses: u32,
    _in_addresses: *const AudioObjectPropertyAddress,
    in_client_data: *mut c_void,
) -> OSStatus {
    if in_client_data.is_null() {
        return OSSSTATUS_NO_ERROR;
    }

    // SAFETY: the only non-null client data registered with this callback is the pointer created in
    // `DeviceMonitor::run()`, which points at a `Box::leak`ed `Sender` that is never freed, so the reference
    // is valid for `'static`. `Sender` is `Sync`, so a shared reference from CoreAudio's thread is sound.
    let rescan_sender = unsafe { &*in_client_data.cast::<Sender<AudioDeviceUpdateEvents>>() };

    // A `false` result (receiver gone) only happens at shutdown; there is nothing useful to do with it here.
    let _ = request_device_list_rescan(rescan_sender);

    OSSSTATUS_NO_ERROR
}

pub fn get_audio_device_list() -> Result<Vec<String>> {
    log::trace!(target: "audio::device", "Enumerating CoreAudio devices");
    let device_ids = get_audio_device_ids_for_scope(Scope::Output)?;
    Ok(device_ids
        .iter()
        .filter(|device_id| {
            get_audio_device_supports_scope(**device_id, Scope::Output)
                .is_ok_and(|device_supports_scope| device_supports_scope)
        })
        .filter_map(|device_id| get_device_name(*device_id).ok())
        .collect::<Vec<String>>())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossbeam_channel::bounded;

    #[test]
    fn request_device_list_rescan_coalesces_into_a_single_pending_request_without_blocking() {
        let (sender, receiver) = bounded(crate::constants::DEVICE_RESCAN_CHANNEL_CAPACITY);

        assert!(request_device_list_rescan(&sender));
        assert!(request_device_list_rescan(&sender));
        assert!(request_device_list_rescan(&sender));

        let expected = 1;
        assert_eq!(receiver.len(), expected);
        assert!(matches!(
            receiver.try_recv(),
            Ok(AudioDeviceUpdateEvents::OutputDeviceListChanged)
        ));
    }

    #[test]
    fn request_device_list_rescan_reports_a_disconnected_receiver_without_panicking() {
        let (sender, receiver) = bounded(crate::constants::DEVICE_RESCAN_CHANNEL_CAPACITY);
        drop(receiver);

        assert!(!request_device_list_rescan(&sender));
    }

    #[test]
    fn stop_on_a_monitor_that_never_ran_is_ok() {
        let (sender, _receiver) = bounded(crate::constants::DEVICE_RESCAN_CHANNEL_CAPACITY);
        let mut monitor = DeviceMonitor::new(sender);

        assert!(monitor.stop().is_ok());
    }
}
