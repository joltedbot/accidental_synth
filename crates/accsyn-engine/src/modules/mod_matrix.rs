//! Modulation matrix management for the `AccSyn` synthesizer.
//!
//! Provides a Modulation Matrix, modulation selection and routing, mappings of modulation sources to destinations
#![warn(missing_docs)]

use crate::modules::envelope::Envelope;
use crate::modules::lfo::Lfo;
use serde::{Deserialize, Serialize};
use std::cmp::PartialEq;
use std::sync::atomic::{AtomicI32, AtomicU8};
use strum::IntoEnumIterator;
use strum_macros::{EnumCount, EnumIter, FromRepr};

/// The available modulation sources for the mod mad matrix. A destination can have 0 or 1 sources
#[derive(
    Debug, Default, Clone, Copy, PartialEq, Serialize, Deserialize, EnumCount, EnumIter, FromRepr,
)]
#[repr(i32)]
pub enum Source {
    #[default]
    /// Indicates the user selected no source and also acts as the default
    None,
    /// Midi note velocity modulation source
    Velocity,
    /// Modulation Wheel (Mod Wheel) modulation source
    ModWheel,
    /// Monophonic Channel Aftertouch modulation source
    Aftertouch,
    /// Dedicated LFO for oscillator vibrato (pitch modulation)
    VibratoLfo,
    /// Freely Assignable LFO modulation source 1
    Lfo1,
    /// Freely Assignable LFO modulation source 2
    Lfo2,
    /// Dedicated Envelope for the amplifier
    AmpEnvelope,
    /// Dedicated Envelope for the filter cutoff
    FilterEnvelope,
    /// Freely Assignable Envelope Generator modulation source 1
    Envelope1,
    /// Freely Assignable Envelope Generator modulation source 2
    Envelope2,
}

/// The available modulation destination for the mod mad matrix. A destination can have 0 or 1 sources
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    Default,
    Serialize,
    Deserialize,
    EnumCount,
    EnumIter,
    FromRepr,
)]
#[repr(i32)]
pub enum Destination {
    #[default]
    /// Indicated User Selected or Default value of no destination
    None,
    /// Main output amplifiers envelope destination
    Amplifier,
    /// Main filter cutoff envelope modulation destination
    FilterCutoffEG,
    /// Main filter cutoff modulation. Layers on top of the filter cutoff envelope
    FilterCutoff,
    /// Oscillator vibrato (pitch modulation) destination
    Vibrato,
    /// Oscillator vibrato (pitch modulation) lfo amount destination
    VibratoAmount,
    /// Oscillator pitch envelope modulation destination
    OscPitchEG,
    /// Oscillator clipper boost modulation destination
    OscClipperBoost,
}

/// A single mapping of a modulation source to a destination
#[derive(Debug, Serialize, Deserialize)]
pub struct Route {
    pub(crate) destination: AtomicI32,
    pub(crate) source: AtomicI32,
}

#[derive(Default, Clone, Copy, Serialize, Deserialize)]
struct SourceValues {
    none: f32,
    mod_wheel: f32,
    aftertouch: f32,
    velocity: f32,
    vibrato_lfo: f32,
    lfo1: f32,
    lfo2: f32,
    amp_envelope: f32,
    filter_envelope: f32,
    envelope1: f32,
    envelope2: f32,
}

/// A modulation matrix for the accidental synthesizer
pub(crate) struct ModMatrix {
    source_values: SourceValues,
    pub(crate) vibrato_lfo: Lfo,
    pub(crate) lfo1: Lfo,
    pub(crate) lfo2: Lfo,
    pub(crate) amp_envelope: Envelope,
    pub(crate) filter_envelope: Envelope,
    pub(crate) envelope1: Envelope,
    pub(crate) envelope2: Envelope,
}

impl ModMatrix {
    /// Creates a new modulation matrix with modulation sources using the supplied sample rate
    #[must_use]
    pub fn new(sample_rate: u32) -> Self {
        ModMatrix {
            source_values: SourceValues::default(),
            vibrato_lfo: Lfo::new(sample_rate),
            lfo1: Lfo::new(sample_rate),
            lfo2: Lfo::new(sample_rate),
            amp_envelope: Envelope::new(sample_rate),
            filter_envelope: Envelope::new(sample_rate),
            envelope1: Envelope::new(sample_rate),
            envelope2: Envelope::new(sample_rate),
        }
    }

    /// Generate and store the next value for all local modulation sources
    pub fn generate(&mut self) {
        for source in Source::iter() {
            match source {
                Source::None | Source::ModWheel | Source::Aftertouch | Source::Velocity => {}
                Source::VibratoLfo => {
                    self.source_values.vibrato_lfo = self.vibrato_lfo.generate(None);
                }
                Source::Lfo1 => {
                    self.source_values.lfo1 = self.lfo1.generate(None);
                }
                Source::Lfo2 => {
                    self.source_values.lfo2 = self.lfo2.generate(None);
                }
                Source::AmpEnvelope => {
                    self.source_values.amp_envelope = self.amp_envelope.generate();
                }
                Source::FilterEnvelope => {
                    self.source_values.filter_envelope = self.filter_envelope.generate();
                }
                Source::Envelope1 => {
                    self.source_values.envelope1 = self.envelope1.generate();
                }
                Source::Envelope2 => {
                    self.source_values.envelope2 = self.envelope2.generate();
                }
            }
        }
    }

    /// Get the current modulation source value (f32) for the specified destination
    pub fn modulate(&mut self, source: i32) -> f32 {
        let Some(source) = Source::from_repr(source) else {
            return 0.0;
        };

        match source {
            Source::None => self.source_values.none,
            Source::ModWheel => self.source_values.mod_wheel,
            Source::Aftertouch => self.source_values.aftertouch,
            Source::Velocity => self.source_values.velocity,
            Source::VibratoLfo => self.source_values.vibrato_lfo,
            Source::Lfo1 => self.source_values.lfo1,
            Source::Lfo2 => self.source_values.lfo2,
            Source::AmpEnvelope => self.source_values.amp_envelope,
            Source::FilterEnvelope => self.source_values.filter_envelope,
            Source::Envelope1 => self.source_values.envelope1,
            Source::Envelope2 => self.source_values.envelope2,
        }
    }

    /// Set the current normalized aftertouch value
    pub fn set_aftertouch(&mut self, aftertouch: f32) {
        self.source_values.aftertouch = aftertouch;
    }

    /// Set the current normalized mod wheel value
    pub fn set_mod_wheel(&mut self, mod_wheel: f32) {
        self.source_values.mod_wheel = mod_wheel;
    }

    /// Set the current normalized mod wheel value
    pub fn set_velocity(&mut self, velocity: f32) {
        self.source_values.velocity = velocity;
    }

    /// Set the vibrato modulation range
    pub fn set_vibrato_range(&mut self, range: f32) {
        self.vibrato_lfo.set_range(range);
    }

    /// Checks and consumes the gate flag to trigger note-on or note-off transitions.
    pub fn check_gate(&mut self, gate_flag: &AtomicU8) {
        self.envelope1.check_gate(gate_flag);
        self.envelope2.check_gate(gate_flag);
    }
}
