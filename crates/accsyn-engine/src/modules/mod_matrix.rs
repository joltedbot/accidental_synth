//! Modulation matrix management for the `AccSyn` synthesizer.
//!
//! Provides a Modulation Matrix, modulation selection and routing, mappings of modulation sources to destinations
#![warn(missing_docs)]

use crate::modules::envelope::Envelope;
use crate::modules::lfo::Lfo;
use crate::modules::sample_and_hold::SampleAndHold;
use accsyn_core::parameter_types::NormalizedValue;
use serde::{Deserialize, Serialize};
use std::cmp::PartialEq;
use std::sync::atomic::AtomicI32;
use std::sync::atomic::Ordering::Relaxed;
use strum::IntoEnumIterator;
use strum_macros::{EnumCount, EnumIter, FromRepr};

/// Parameters for the modulation matrix
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ModMatrixParameters {
    pub(crate) routes: Vec<Route>,
    /// The speed of the sample and hold noise clock source
    pub sandh_speed: NormalizedValue,
}

impl ModMatrixParameters {
    /// Connect a modulation source to modulation destination.
    /// Destinations can only have one source but sources can be applied to multiple destinations
    pub fn update_route(&self, destination: i32, source: i32) {
        if let Some(route) = self
            .routes
            .iter()
            .find(|route| route.destination.load(Relaxed) == destination)
        {
            route.source.store(source, Relaxed);
        }
    }

    /// Return the source mapped to this destination if any
    #[must_use]
    pub fn source_from_destination(&self, destination: Destination) -> AtomicI32 {
        let route = self
            .routes
            .iter()
            .find(|route| route.destination.load(Relaxed) == destination as i32);

        if let Some(route) = route {
            AtomicI32::from(route.source.load(Relaxed))
        } else {
            AtomicI32::from(Source::default() as i32)
        }
    }
}

/// The range or polarity of modulation sources
#[derive(
    Debug, Default, Clone, Copy, PartialEq, Serialize, Deserialize, EnumCount, EnumIter, FromRepr,
)]
#[repr(i32)]
pub enum SourcePolarity {
    /// Positive Normalized Values from 0.0 - 1.0
    UniPolar,
    /// Bi-Polar Normalized values from -1.0 - 1.0
    #[default]
    BiPolar,
    /// Value is fixed. Used for None which always returns 0.0
    Fixed,
}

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
    /// Sample And Hold Modulation Source
    SampleAndHold,
    /// White Noise Modulation Source
    Noise,
}

impl Source {
    /// Returns the polarity/range of a given modulation source
    #[must_use]
    pub fn polarity(&self) -> SourcePolarity {
        match self {
            Source::None => SourcePolarity::Fixed,
            Source::Velocity
            | Source::ModWheel
            | Source::Aftertouch
            | Source::AmpEnvelope
            | Source::FilterEnvelope
            | Source::Envelope1
            | Source::Envelope2 => SourcePolarity::UniPolar,
            Source::VibratoLfo
            | Source::Lfo1
            | Source::Lfo2
            | Source::SampleAndHold
            | Source::Noise => SourcePolarity::BiPolar,
        }
    }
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
    /// Modulate the shape specific modulation destination (ie. Pulse gets PWM)
    OscShapeSpecific,
    /// Sample And Hold modulation input destination
    SampleAndHoldInput,
    /// Sample And Hold modulation clock destination
    SampleAndHoldClock,
    /// Sub Oscillator Quad Mixer Input Level destination
    QuadMixerInputSub,
    /// Oscillator One Quad Mixer Input Level destination
    QuadMixerInputOne,
    /// Oscillator Two Quad Mixer Input Level destination
    QuadMixerInputTwo,
    /// Oscillator Three Quad Mixer Input Level destination
    QuadMixerInputThree,
    /// Portamento Time destination
    PortamentoTime,
    /// Filter Resonance
    FilterResonance,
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
    sample_and_hold: f32,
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
    pub(crate) sample_and_hold: SampleAndHold,
    sample_and_hold_input_source_id: i32,
    sample_and_hold_clock_source_id: i32,
}

impl ModMatrix {
    /// Creates a new modulation matrix with modulation sources using the supplied sample rate
    #[must_use]
    pub fn new(sample_rate: u32) -> Self {
        ModMatrix {
            sample_and_hold_input_source_id: Default::default(),
            sample_and_hold_clock_source_id: Default::default(),
            source_values: SourceValues::default(),
            vibrato_lfo: Lfo::new(sample_rate),
            lfo1: Lfo::new(sample_rate),
            lfo2: Lfo::new(sample_rate),
            amp_envelope: Envelope::new(sample_rate),
            filter_envelope: Envelope::new(sample_rate),
            envelope1: Envelope::new(sample_rate),
            envelope2: Envelope::new(sample_rate),
            sample_and_hold: SampleAndHold::new(),
        }
    }

    /// Generate and store the next value for all local modulation sources
    pub fn generate(&mut self) {
        for source in Source::iter() {
            match source {
                Source::None
                | Source::ModWheel
                | Source::Aftertouch
                | Source::Velocity
                | Source::Noise => {}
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
                Source::SampleAndHold => {
                    let source =
                        Source::from_repr(self.sample_and_hold_clock_source_id).unwrap_or_default();
                    self.sample_and_hold
                        .set_clock_source_polarity(source.polarity());
                    let input_value = self
                        .modulate(self.sample_and_hold_input_source_id)
                        .unwrap_or_default();
                    let clock_value = self
                        .modulate(self.sample_and_hold_clock_source_id)
                        .unwrap_or_default();
                    self.source_values.sample_and_hold =
                        self.sample_and_hold.generate(input_value, clock_value);
                }
            }
        }
    }

    /// Get the current modulation source value (f32) for the specified destination
    pub fn modulate(&mut self, source: i32) -> Option<f32> {
        let source = Source::from_repr(source)?;

        match source {
            Source::None => None,
            Source::ModWheel => Some(self.source_values.mod_wheel),
            Source::Aftertouch => Some(self.source_values.aftertouch),
            Source::Velocity => Some(self.source_values.velocity),
            Source::VibratoLfo => Some(self.source_values.vibrato_lfo),
            Source::Lfo1 => Some(self.source_values.lfo1),
            Source::Lfo2 => Some(self.source_values.lfo2),
            Source::AmpEnvelope => Some(self.source_values.amp_envelope),
            Source::FilterEnvelope => Some(self.source_values.filter_envelope),
            Source::Envelope1 => Some(self.source_values.envelope1),
            Source::Envelope2 => Some(self.source_values.envelope2),
            Source::SampleAndHold => Some(self.source_values.sample_and_hold),
            Source::Noise => Some(rand::random_range(-1.0..=1.0)),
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

    pub fn set_parameters(&mut self, parameters: &ModMatrixParameters) {
        self.sample_and_hold
            .set_speed(parameters.sandh_speed.load());
    }

    pub(crate) fn set_sample_and_hold_input_source(&mut self, source_id: i32) {
        self.sample_and_hold_input_source_id = source_id;
    }

    pub(crate) fn set_sample_and_hold_clock_source(&mut self, source_id: i32) {
        let is_noise_mode = source_id == Source::Noise as i32;
        self.sample_and_hold.enable_noise_clock_mode(is_noise_mode);
        self.sample_and_hold_clock_source_id = source_id;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use accsyn_core::casting::usize_to_i32_clamped;
    use accsyn_core::math::f32s_are_equal;
    use strum::EnumCount;

    const SAMPLE_RATE: u32 = 44100;

    fn assert_f32_eq(actual: f32, expected: f32) {
        assert!(
            f32s_are_equal(actual, expected),
            "Expected: {expected}, got: {actual}"
        );
    }

    fn route(destination: Destination, source: Source) -> Route {
        Route {
            destination: AtomicI32::new(destination as i32),
            source: AtomicI32::new(source as i32),
        }
    }

    fn parameters_with(routes: Vec<Route>) -> ModMatrixParameters {
        ModMatrixParameters {
            routes,
            sandh_speed: NormalizedValue::default(),
        }
    }

    // ModMatrixParameters

    #[test]
    fn test_source_from_destination_returns_mapped_source() {
        let parameters = parameters_with(vec![route(Destination::Vibrato, Source::Lfo1)]);

        let actual = parameters
            .source_from_destination(Destination::Vibrato)
            .load(Relaxed);

        assert_eq!(actual, Source::Lfo1 as i32);
    }

    #[test]
    fn test_source_from_destination_unrouted_returns_default_source() {
        let parameters = parameters_with(vec![route(Destination::Vibrato, Source::Lfo1)]);

        let actual = parameters
            .source_from_destination(Destination::Amplifier)
            .load(Relaxed);

        assert_eq!(actual, Source::default() as i32);
    }

    #[test]
    fn test_source_from_destination_empty_routes_returns_default_source() {
        let parameters = ModMatrixParameters::default();

        let actual = parameters
            .source_from_destination(Destination::FilterCutoff)
            .load(Relaxed);

        assert_eq!(actual, Source::None as i32);
    }

    #[test]
    fn test_update_route_changes_matching_destination_only() {
        let parameters = parameters_with(vec![
            route(Destination::Amplifier, Source::AmpEnvelope),
            route(Destination::FilterCutoff, Source::None),
        ]);

        parameters.update_route(Destination::FilterCutoff as i32, Source::Lfo2 as i32);

        let changed = parameters
            .source_from_destination(Destination::FilterCutoff)
            .load(Relaxed);
        let untouched = parameters
            .source_from_destination(Destination::Amplifier)
            .load(Relaxed);
        assert_eq!(changed, Source::Lfo2 as i32);
        assert_eq!(untouched, Source::AmpEnvelope as i32);
    }

    #[test]
    fn test_update_route_unknown_destination_is_a_no_op() {
        let parameters = parameters_with(vec![route(Destination::Amplifier, Source::AmpEnvelope)]);

        parameters.update_route(Destination::Vibrato as i32, Source::Lfo1 as i32);

        let actual = parameters
            .source_from_destination(Destination::Amplifier)
            .load(Relaxed);
        assert_eq!(actual, Source::AmpEnvelope as i32);
        assert_eq!(parameters.routes.len(), 1, "No route should be created");
    }

    #[test]
    fn test_one_source_can_feed_multiple_destinations() {
        let parameters = parameters_with(vec![
            route(Destination::Vibrato, Source::None),
            route(Destination::FilterCutoff, Source::None),
        ]);

        parameters.update_route(Destination::Vibrato as i32, Source::ModWheel as i32);
        parameters.update_route(Destination::FilterCutoff as i32, Source::ModWheel as i32);

        for destination in [Destination::Vibrato, Destination::FilterCutoff] {
            let actual = parameters
                .source_from_destination(destination)
                .load(Relaxed);
            assert_eq!(actual, Source::ModWheel as i32);
        }
    }

    // Source / Destination enums

    #[test]
    fn test_source_discriminants_round_trip_through_from_repr() {
        for source in Source::iter() {
            assert_eq!(Source::from_repr(source as i32), Some(source));
        }
    }

    #[test]
    fn test_destination_discriminants_round_trip_through_from_repr() {
        for destination in Destination::iter() {
            assert_eq!(
                Destination::from_repr(destination as i32),
                Some(destination)
            );
        }
    }

    #[test]
    fn test_from_repr_out_of_range_is_none() {
        assert_eq!(Source::from_repr(usize_to_i32_clamped(Source::COUNT)), None);
        assert_eq!(Source::from_repr(-1), None);
        assert_eq!(
            Destination::from_repr(usize_to_i32_clamped(Destination::COUNT)),
            None
        );
        assert_eq!(Destination::from_repr(-1), None);
    }

    #[test]
    fn test_defaults_are_none() {
        assert_eq!(Source::default(), Source::None);
        assert_eq!(Destination::default(), Destination::None);
    }

    // ModMatrix

    #[test]
    fn test_modulate_unknown_source_id_returns_zero() {
        let mut matrix = ModMatrix::new(SAMPLE_RATE);

        assert_f32_eq(matrix.modulate(-1).unwrap_or_default(), 0.0);
        assert_f32_eq(
            matrix
                .modulate(usize_to_i32_clamped(Source::COUNT))
                .unwrap_or_default(),
            0.0,
        );
    }

    #[test]
    fn test_modulate_none_is_zero() {
        let mut matrix = ModMatrix::new(SAMPLE_RATE);

        assert_f32_eq(
            matrix.modulate(Source::None as i32).unwrap_or_default(),
            0.0,
        );
    }

    #[test]
    fn test_setters_feed_their_sources() {
        let mut matrix = ModMatrix::new(SAMPLE_RATE);

        matrix.set_mod_wheel(0.25);
        matrix.set_aftertouch(0.5);
        matrix.set_velocity(0.75);

        assert_f32_eq(
            matrix.modulate(Source::ModWheel as i32).unwrap_or_default(),
            0.25,
        );
        assert_f32_eq(
            matrix
                .modulate(Source::Aftertouch as i32)
                .unwrap_or_default(),
            0.5,
        );
        assert_f32_eq(
            matrix.modulate(Source::Velocity as i32).unwrap_or_default(),
            0.75,
        );
    }

    #[test]
    fn test_noise_source_stays_within_bipolar_range() {
        let mut matrix = ModMatrix::new(SAMPLE_RATE);

        for _ in 0..1000 {
            let actual = matrix.modulate(Source::Noise as i32).unwrap_or_default();
            assert!(
                (-1.0..=1.0).contains(&actual),
                "Noise out of range: {actual}"
            );
        }
    }

    #[test]
    fn test_noise_source_is_not_constant() {
        let mut matrix = ModMatrix::new(SAMPLE_RATE);

        let first = matrix.modulate(Source::Noise as i32);
        let varies = (0..100).any(|_| {
            !f32s_are_equal(
                matrix.modulate(Source::Noise as i32).unwrap_or_default(),
                first.unwrap_or_default(),
            )
        });

        assert!(varies, "Noise should produce differing values");
    }

    #[test]
    fn test_generate_leaves_externally_set_sources_untouched() {
        let mut matrix = ModMatrix::new(SAMPLE_RATE);
        matrix.set_mod_wheel(0.4);
        matrix.set_aftertouch(0.6);
        matrix.set_velocity(0.8);

        matrix.generate();

        assert_f32_eq(
            matrix.modulate(Source::ModWheel as i32).unwrap_or_default(),
            0.4,
        );
        assert_f32_eq(
            matrix
                .modulate(Source::Aftertouch as i32)
                .unwrap_or_default(),
            0.6,
        );
        assert_f32_eq(
            matrix.modulate(Source::Velocity as i32).unwrap_or_default(),
            0.8,
        );
    }

    #[test]
    fn test_generate_updates_internal_source_values() {
        let mut matrix = ModMatrix::new(SAMPLE_RATE);
        matrix.lfo1.set_center_value(0.5);
        matrix.lfo1.set_range(0.0);

        matrix.generate();

        let expected = matrix.lfo1.generate(None);
        let actual = matrix.modulate(Source::Lfo1 as i32).unwrap_or_default();
        assert!(
            (actual - expected).abs() < 0.01,
            "Expected near: {expected}, got: {actual}"
        );
    }

    #[test]
    fn test_sample_and_hold_samples_input_on_clock_edge() {
        let mut matrix = ModMatrix::new(SAMPLE_RATE);
        matrix.set_sample_and_hold_input_source(Source::Velocity as i32);
        matrix.set_sample_and_hold_clock_source(Source::ModWheel as i32);
        let sample_and_hold = Source::SampleAndHold as i32;

        // ModWheel is unipolar, so 0.0 is a legitimate low clock state
        matrix.set_velocity(0.7);
        matrix.set_mod_wheel(0.0);
        matrix.generate();
        assert_f32_eq(matrix.modulate(sample_and_hold).unwrap_or_default(), 0.0);

        // Rising clock edge captures the current input
        matrix.set_mod_wheel(1.0);
        matrix.generate();
        assert_f32_eq(matrix.modulate(sample_and_hold).unwrap_or_default(), 0.7);

        // Input changes while the clock stays high: value is held
        matrix.set_velocity(0.2);
        matrix.generate();
        assert_f32_eq(matrix.modulate(sample_and_hold).unwrap_or_default(), 0.7);

        // Clock falls then rises again: new input captured
        matrix.set_mod_wheel(0.0);
        matrix.generate();
        matrix.set_mod_wheel(1.0);
        matrix.generate();
        assert_f32_eq(matrix.modulate(sample_and_hold).unwrap_or_default(), 0.2);
    }

    #[test]
    fn test_source_polarity_classification() {
        assert_eq!(Source::None.polarity(), SourcePolarity::Fixed);
        for source in [
            Source::Velocity,
            Source::ModWheel,
            Source::Aftertouch,
            Source::AmpEnvelope,
            Source::FilterEnvelope,
            Source::Envelope1,
            Source::Envelope2,
        ] {
            assert_eq!(source.polarity(), SourcePolarity::UniPolar, "{source:?}");
        }
        for source in [
            Source::VibratoLfo,
            Source::Lfo1,
            Source::Lfo2,
            Source::SampleAndHold,
            Source::Noise,
        ] {
            assert_eq!(source.polarity(), SourcePolarity::BiPolar, "{source:?}");
        }
    }

    #[test]
    fn test_source_polarity_default_is_bipolar() {
        assert_eq!(SourcePolarity::default(), SourcePolarity::BiPolar);
    }

    #[test]
    fn test_set_sample_and_hold_sources_store_ids() {
        let mut matrix = ModMatrix::new(SAMPLE_RATE);

        matrix.set_sample_and_hold_input_source(Source::Lfo2 as i32);
        matrix.set_sample_and_hold_clock_source(Source::Lfo1 as i32);

        assert_eq!(matrix.sample_and_hold_input_source_id, Source::Lfo2 as i32);
        assert_eq!(matrix.sample_and_hold_clock_source_id, Source::Lfo1 as i32);
    }
}
