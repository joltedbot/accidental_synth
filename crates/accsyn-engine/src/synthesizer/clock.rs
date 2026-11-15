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
        log::debug!(target: "synthesizer::clock", "Constructing Internal Clock");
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
                    break;
                }

                log::trace!(target: "synthesizer::clock", "internal clock - spin sleeping");
                spin_sleep::sleep(thirty_second_note_duration);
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    const RECEIVE_TIMEOUT: Duration = Duration::from_secs(2);

    #[test]
    fn clock_parameters_default_to_internal_source_at_default_bpm() {
        let parameters = ClockParameters::default();
        let expected = Defaults::BEATS_PER_MINUTE;

        assert_eq!(parameters.midi_bpm.load(Relaxed), expected);
        assert_eq!(parameters.internal_bpm.load(Relaxed), expected);
        assert!(!parameters.source_is_midi.load(Relaxed));
    }

    #[test]
    fn bpm_from_current_source_follows_the_selected_source() {
        let parameters = ClockParameters::default();
        parameters.midi_bpm.store(90, Relaxed);
        parameters.internal_bpm.store(140, Relaxed);

        parameters.source_is_midi.store(false, Relaxed);
        let expected = 140;
        assert_eq!(parameters.bpm_from_current_source(), expected);

        parameters.source_is_midi.store(true, Relaxed);
        let expected = 90;
        assert_eq!(parameters.bpm_from_current_source(), expected);
    }

    #[test]
    fn tick_is_32nd_note_is_true_only_on_every_third_pulse() {
        let mut clock = Clock::new();
        let expected_pattern = [false, false, true];

        for cycle in 0..4 {
            for (pulse, expected) in expected_pattern.iter().enumerate() {
                let actual = clock.tick_is_32nd_note();
                assert_eq!(
                    actual, *expected,
                    "cycle {cycle}, pulse {pulse}: Expected: {expected}, got: {actual}"
                );
            }
        }
    }

    #[test]
    fn thirty_second_note_duration_from_bpm_matches_known_tempos() {
        let cases = [
            (60, Duration::from_millis(125)),
            (120, Duration::from_micros(62_500)),
            (240, Duration::from_micros(31_250)),
        ];

        for (bpm, expected) in cases {
            let actual = thirty_second_note_duration_from_bpm(bpm);
            assert_eq!(actual, expected, "bpm {bpm}");
        }
    }

    #[test]
    fn thirty_second_note_duration_from_bpm_clamps_out_of_range_bpm() {
        let expected_at_min = thirty_second_note_duration_from_bpm(Defaults::MIN_BEATS_PER_MINUTE);
        let expected_at_max = thirty_second_note_duration_from_bpm(Defaults::MAX_BEATS_PER_MINUTE);

        assert_eq!(thirty_second_note_duration_from_bpm(0), expected_at_min);
        assert_eq!(
            thirty_second_note_duration_from_bpm(Defaults::MIN_BEATS_PER_MINUTE - 1),
            expected_at_min
        );
        assert_eq!(
            thirty_second_note_duration_from_bpm(Defaults::MAX_BEATS_PER_MINUTE + 1),
            expected_at_max
        );
        assert_eq!(
            thirty_second_note_duration_from_bpm(u16::MAX),
            expected_at_max
        );
    }

    #[test]
    fn bpm_from_thirty_second_note_duration_matches_known_durations() {
        let cases = [
            (Duration::from_millis(125), 60),
            (Duration::from_micros(62_500), 120),
            (Duration::from_micros(31_250), 240),
        ];

        for (duration, expected) in cases {
            let actual = bpm_from_thirty_second_note_duration(duration);
            assert_eq!(actual, expected, "duration {duration:?}");
        }
    }

    #[test]
    fn bpm_from_thirty_second_note_duration_rounds_to_nearest_bpm() {
        // 62ms * 8 = 496ms per beat = 120.97 bpm
        let actual = bpm_from_thirty_second_note_duration(Duration::from_millis(62));
        let expected = 121;

        assert_eq!(actual, expected);
    }

    #[test]
    fn bpm_from_thirty_second_note_duration_clamps_to_supported_range() {
        let too_slow = Duration::from_secs(10);
        let too_fast = Duration::from_micros(1);
        let zero = Duration::ZERO;

        assert_eq!(
            bpm_from_thirty_second_note_duration(too_slow),
            Defaults::MIN_BEATS_PER_MINUTE
        );
        assert_eq!(
            bpm_from_thirty_second_note_duration(too_fast),
            Defaults::MAX_BEATS_PER_MINUTE
        );
        assert_eq!(
            bpm_from_thirty_second_note_duration(zero),
            Defaults::MAX_BEATS_PER_MINUTE,
            "a zero duration (divide by zero) must clamp rather than panic"
        );
    }

    #[test]
    fn bpm_and_duration_conversions_round_trip_across_the_supported_range() {
        for bpm in Defaults::MIN_BEATS_PER_MINUTE..=Defaults::MAX_BEATS_PER_MINUTE {
            let duration = thirty_second_note_duration_from_bpm(bpm);
            let actual = bpm_from_thirty_second_note_duration(duration);
            assert_eq!(actual, bpm, "round trip failed for {bpm} bpm");
        }
    }

    #[test]
    fn internal_clock_sends_ticks_paced_by_the_internal_bpm() {
        let parameters = Arc::new(ClockParameters::default());
        parameters
            .internal_bpm
            .store(Defaults::MAX_BEATS_PER_MINUTE, Relaxed);
        let tick_duration = thirty_second_note_duration_from_bpm(Defaults::MAX_BEATS_PER_MINUTE);
        let mut clock = Clock::new();
        let receiver = clock.get_tick_receiver();

        let started = Instant::now();
        clock.start_internal_clock(&parameters);

        for tick in 0..3 {
            let receiver_result = receiver.recv_timeout(RECEIVE_TIMEOUT);
            assert_eq!(receiver_result, Ok(true), "tick {tick} was not received");
        }

        // The first tick is sent immediately, so the third cannot arrive before two full periods.
        let minimum_elapsed = tick_duration * 2;
        let elapsed = started.elapsed();
        assert!(
            elapsed >= minimum_elapsed,
            "Expected at least: {minimum_elapsed:?}, got: {elapsed:?}"
        );
    }
}
