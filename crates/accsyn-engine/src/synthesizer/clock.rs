use accsyn_core::casting::f64_to_u16_clamped;
use accsyn_core::defaults::Defaults;
use crossbeam_channel::{Receiver, Sender};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::{AtomicBool, AtomicU16};
use std::thread;
use std::time::Duration;

const PULSES_PER_THIRTY_SECOND_NOTE: u8 = 3; // 24 PPQN / 8 thirty-second notes per quarter note;
const CLOCK_MESSAGE_CAPACITY: usize = 2;

/// Parameters for the clock and clock synchronization
#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ClockParameters {
    /// The bpm set by the midi clock source
    pub midi_bpm: AtomicU16,
    /// The bpm set by the internal clock source
    pub internal_bpm: AtomicU16,
    /// Indicates if the current clock source is midi rather than internal
    pub source_is_midi: AtomicBool,
}

impl Default for ClockParameters {
    fn default() -> Self {
        Self {
            midi_bpm: AtomicU16::new(Defaults::BEATS_PER_MINUTE),
            internal_bpm: AtomicU16::new(Defaults::BEATS_PER_MINUTE),
            source_is_midi: AtomicBool::new(false),
        }
    }
}

impl ClockParameters {
    pub(crate) fn bpm_from_current_source(&self) -> u16 {
        if self.source_is_midi.load(Relaxed) {
            self.midi_bpm.load(Relaxed)
        } else {
            self.internal_bpm.load(Relaxed)
        }
    }
}

/// A clock object for used to set clock synced parameters
pub struct Clock {
    counter: u8,
    tick_sender: Sender<bool>,
    tick_receiver: Receiver<bool>,
}

impl Clock {
    #[must_use]
    pub(crate) fn new() -> Self {
        let (clock_tick_sender, clock_tick_receiver) =
            crossbeam_channel::bounded(CLOCK_MESSAGE_CAPACITY);

        Self {
            counter: 0,
            tick_sender: clock_tick_sender,
            tick_receiver: clock_tick_receiver,
        }
    }

    pub(crate) fn tick_is_32nd_note(&mut self) -> bool {
        self.counter += 1;

        if self.counter == PULSES_PER_THIRTY_SECOND_NOTE {
            self.counter = 0;
            true
        } else {
            false
        }
    }

    pub(crate) fn get_tick_receiver(&self) -> Receiver<bool> {
        self.tick_receiver.clone()
    }

    pub(crate) fn start_internal_clock(&mut self, clock_parameters: &Arc<ClockParameters>) {
        let thread_clock_tick_sender = self.tick_sender.clone();
        let parameters = clock_parameters.clone();

        thread::spawn(move || {
            let mut bpm = parameters.internal_bpm.load(Relaxed);
            let mut thirty_second_note_duration = thirty_second_note_duration_from_bpm(bpm);

            loop {
                let new_bpm = parameters.internal_bpm.load(Relaxed);
                if bpm != new_bpm {
                    bpm = new_bpm;
                    thirty_second_note_duration = thirty_second_note_duration_from_bpm(bpm);
                }
                if let Err(error) = thread_clock_tick_sender.send(true) {
                    log::warn!(target: "synthesizer::clock", "Failed to send internal clock tick update {error:#?}");
                } else {
                    log::trace!(target: "synthesizer::clock", "internal clock - spin sleeping");
                    spin_sleep::sleep(thirty_second_note_duration);
                }
            }
        });
    }
}

pub(crate) fn bpm_from_thirty_second_note_duration(length_of_thirty_second_note: Duration) -> u16 {
    let length_of_beat_in_microseconds = length_of_thirty_second_note.as_micros() * 8;

    // Beats per minute is constrained to a minimum value of 20 by convention and enforced by the application
    // That is 3_000_000_000 microseconds per beat well within an f64's range
    #[allow(clippy::cast_precision_loss)]
    let beats_per_minute =
        Defaults::MICROSECONDS_PER_MINUTE / length_of_beat_in_microseconds as f64;

    // The value is clamped to constants that are well within u16 values 20-400
    f64_to_u16_clamped(beats_per_minute.round()).clamp(
        Defaults::MIN_BEATS_PER_MINUTE,
        Defaults::MAX_BEATS_PER_MINUTE,
    )
}

/// Get the duration of a 32nd note (the minimum length of action for clock sync) from the bpm
#[must_use]
pub fn thirty_second_note_duration_from_bpm(bpm: u16) -> Duration {
    let length_of_beat_in_nanos = (Defaults::MICROSECONDS_PER_MINUTE
        / f64::from(bpm.clamp(
            Defaults::MIN_BEATS_PER_MINUTE,
            Defaults::MAX_BEATS_PER_MINUTE,
        )))
        * 1000.0;

    let length_of_thirty_second_note_in_nanos = length_of_beat_in_nanos / 8.0;

    // Value is rounded before cast, bounded by a clamp on the bpm, and can not be negative as it comes from bpm
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    Duration::from_nanos(length_of_thirty_second_note_in_nanos.round() as u64)
}
