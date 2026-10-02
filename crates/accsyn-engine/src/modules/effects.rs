use crate::modules::effects::autopan::AutoPan;
use crate::modules::effects::bitcrusher::BitCrusher;
use crate::modules::effects::chorus::Chorus;
use crate::modules::effects::clipper::Clipper;
use crate::modules::effects::compressor::Compressor;
use crate::modules::effects::delay::Delay;
use crate::modules::effects::filter::Filter;
use crate::modules::effects::flanger::Flanger;
use crate::modules::effects::gate::Gate;
use crate::modules::effects::phaser::Phaser;
use crate::modules::effects::rectifier::Rectifier;
use crate::modules::effects::reverb::Reverb;
use crate::modules::effects::saturation::Saturation;
use crate::modules::effects::tremolo::Tremolo;
use crate::modules::effects::wavefolder::WaveFolder;
use accsyn_core::defaults::Defaults;
pub use accsyn_core::effects::EffectIndex;
use accsyn_core::parameter_types::NormalizedValue;
use serde::{Deserialize, Serialize};
use std::f32::consts::FRAC_PI_2;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::{AtomicBool, AtomicI32};
use strum::IntoEnumIterator;

mod autopan;
mod bitcrusher;
mod chorus;
mod clipper;
mod compressor;
mod constants;
mod delay;
mod filter;
mod flanger;
mod gate;
mod phaser;
mod rectifier;
mod reverb;
mod saturation;
mod tremolo;
mod wavefolder;

/// Number of adjustable parameters per audio effect.
pub const PARAMETERS_PER_EFFECT: usize = 4;

/// Trait for audio effects that process stereo sample pairs.
pub trait AudioEffect {
    /// Processes a stereo sample pair through the effect and returns the result.
    fn process_samples(&mut self, samples: (f32, f32), effect: &Parameters) -> (f32, f32);
}

/// Shared atomic parameters for controlling a single audio effect from the UI thread.
#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct EffectParameters {
    /// Index id from the `EffectIndex` enum
    pub index: AtomicI32,
    /// Whether this effect is active in the processing chain.
    pub is_enabled: AtomicBool,
    /// Effect-specific parameter values.
    pub parameters: [NormalizedValue; PARAMETERS_PER_EFFECT],
}

impl EffectParameters {
    /// Replace all the values in this `AudioEffectParameters` with the values from the provided `AudioEffectParameters`.
    pub fn assign_from(&self, effects_parameters: &Self) {
        self.index
            .store(effects_parameters.index.load(Relaxed), Relaxed);
        self.is_enabled
            .store(effects_parameters.is_enabled.load(Relaxed), Relaxed);
        self.parameters
            .iter()
            .enumerate()
            .for_each(|(index, parameter)| {
                parameter.store(effects_parameters.parameters[index].load());
            });
    }
}

impl Default for EffectParameters {
    fn default() -> Self {
        Self {
            index: AtomicI32::new(0),
            is_enabled: AtomicBool::new(false),
            parameters: [
                NormalizedValue::default(),
                NormalizedValue::default(),
                NormalizedValue::default(),
                NormalizedValue::default(),
            ],
        }
    }
}

/// Parameters for the effects to be passed to the processing chain
pub struct Parameters {
    is_enabled: bool,
    parameters: [f32; PARAMETERS_PER_EFFECT],
}

impl Parameters {
    /// Creates default parameters for all effect types.
    #[must_use]
    #[allow(clippy::too_many_lines)]
    pub fn default_all() -> Vec<Self> {
        let mut effect_parameters = Vec::new();

        for effect in EffectIndex::iter() {
            match effect {
                EffectIndex::WaveFolder => effect_parameters.push(Self {
                    is_enabled: false,
                    parameters: Defaults::WAVEFOLDER_PARAMETERS,
                }),
                EffectIndex::Saturation => effect_parameters.push(Self {
                    is_enabled: false,
                    parameters: Defaults::SATURATION_PARAMETERS,
                }),
                EffectIndex::Clipper => effect_parameters.push(Self {
                    is_enabled: false,
                    parameters: Defaults::CLIPPER_PARAMETERS,
                }),
                EffectIndex::Gate => effect_parameters.push(Self {
                    is_enabled: false,
                    parameters: Defaults::GATE_PARAMETERS,
                }),
                EffectIndex::Compressor => effect_parameters.push(Self {
                    is_enabled: false,
                    parameters: Defaults::COMPRESSOR_PARAMETERS,
                }),
                EffectIndex::BitCrusher => effect_parameters.push(Self {
                    is_enabled: false,
                    parameters: Defaults::BITCRUSHER_PARAMETERS,
                }),
                EffectIndex::Rectifier => effect_parameters.push(Self {
                    is_enabled: false,
                    parameters: Defaults::RECTIFIER_PARAMETERS,
                }),
                EffectIndex::Chorus => effect_parameters.push(Self {
                    is_enabled: false,
                    parameters: Defaults::CHORUS_PARAMETERS,
                }),
                EffectIndex::Flanger => effect_parameters.push(Self {
                    is_enabled: false,
                    parameters: Defaults::FLANGER_PARAMETERS,
                }),
                EffectIndex::Phaser => effect_parameters.push(Self {
                    is_enabled: false,
                    parameters: Defaults::PHASER_PARAMETERS,
                }),
                EffectIndex::AutoPan => effect_parameters.push(Self {
                    is_enabled: false,
                    parameters: Defaults::AUTOPAN_PARAMETERS,
                }),
                EffectIndex::Tremolo => effect_parameters.push(Self {
                    is_enabled: false,
                    parameters: Defaults::TREMOLO_PARAMETERS,
                }),
                EffectIndex::Delay => effect_parameters.push(Self {
                    is_enabled: false,
                    parameters: Defaults::DELAY_PARAMETERS,
                }),
                EffectIndex::Reverb => effect_parameters.push(Self {
                    is_enabled: false,
                    parameters: Defaults::REVERB_PARAMETERS,
                }),
                EffectIndex::Filter => effect_parameters.push(Self {
                    is_enabled: false,
                    parameters: Defaults::FILTER_PARAMETERS,
                }),
            }
        }

        effect_parameters
    }
}

/// Audio effects processing chain that applies enabled effects in sequence.
pub struct Effects {
    effects: Vec<Box<dyn AudioEffect>>,
    parameters: Vec<Parameters>,
}

impl Effects {
    /// Creates a new effects chain with all available effects initialized.
    pub(crate) fn new(sample_rate: u32) -> Self {
        let saturation = Box::new(Saturation::new());
        let compressor = Box::new(Compressor::new());
        let wavefolder = Box::new(WaveFolder::new());
        let clipper = Box::new(Clipper::new());
        let gate = Box::new(Gate::new());
        let rectifier = Box::new(Rectifier::new());
        let bitcrusher = Box::new(BitCrusher::new());
        let delay = Box::new(Delay::new(sample_rate));
        let reverb = Box::new(Reverb::new(sample_rate));
        let autopan = Box::new(AutoPan::new(sample_rate));
        let tremolo = Box::new(Tremolo::new(sample_rate));
        let chorus = Box::new(Chorus::new(sample_rate));
        let flanger = Box::new(Flanger::new(sample_rate));
        let phaser = Box::new(Phaser::new(sample_rate));
        let filter = Box::new(Filter::new(sample_rate));

        Self {
            effects: vec![
                saturation, compressor, wavefolder, bitcrusher, clipper, gate, rectifier, chorus,
                flanger, phaser, autopan, tremolo, delay, reverb, filter,
            ],
            parameters: Parameters::default_all(),
        }
    }

    /// Updates all effect parameters from the shared parameter array.
    pub fn set_parameters(&mut self, parameters: &[EffectParameters]) {
        parameters
            .iter()
            .enumerate()
            .for_each(|(index, effect_parameters)| {
                self.parameters[index] = extract_parameters(effect_parameters);
            });
    }

    /// Processes a stereo sample pair through all enabled effects in order.
    pub fn process(&mut self, mut samples: (f32, f32)) -> (f32, f32) {
        for (effect, parameter) in self.effects.iter_mut().zip(self.parameters.iter()) {
            samples = effect.process_samples(samples, parameter);
        }

        samples
    }
}

fn extract_parameters(source: &EffectParameters) -> Parameters {
    Parameters {
        is_enabled: source.is_enabled.load(Relaxed),
        parameters: [
            source.parameters[0].load(),
            source.parameters[1].load(),
            source.parameters[2].load(),
            source.parameters[3].load(),
        ],
    }
}

fn wet_dry_blend(
    dry_samples: (f32, f32),
    wet_samples: (f32, f32),
    blend_amount: f32,
) -> (f32, f32) {
    let angle = blend_amount * FRAC_PI_2; // 0 → π/2
    let dry_gain = angle.cos();
    let wet_gain = angle.sin();

    let left_sample = wet_samples.0.mul_add(wet_gain, dry_samples.0 * dry_gain);
    let right_sample = wet_samples.1.mul_add(wet_gain, dry_samples.1 * dry_gain);

    (left_sample, right_sample)
}

fn interpolate_samples(
    buffer_samples_a: (f32, f32),
    buffer_samples_b: (f32, f32),
    fractional_index: f32,
) -> (f32, f32) {
    let mut interpolated_left = buffer_samples_b.0.mul_add(
        fractional_index,
        buffer_samples_a.0 * (1.0 - fractional_index),
    );
    let mut interpolated_right = buffer_samples_b.1.mul_add(
        fractional_index,
        buffer_samples_a.1 * (1.0 - fractional_index),
    );

    if interpolated_left.is_nan() || interpolated_right.is_nan() {
        interpolated_left = buffer_samples_a.0;
        interpolated_right = buffer_samples_a.1;
    }

    if interpolated_left.is_infinite() || interpolated_right.is_infinite() {
        interpolated_left = buffer_samples_a.0;
        interpolated_right = buffer_samples_a.1;
    }
    (interpolated_left, interpolated_right)
}

fn interpolate_single_sample(
    buffer_samples_a: f32,
    buffer_samples_b: f32,
    fractional_index: f32,
) -> f32 {
    let interpolated_sample = buffer_samples_b.mul_add(
        fractional_index,
        buffer_samples_a * (1.0 - fractional_index),
    );

    if interpolated_sample.is_nan() {
        return buffer_samples_a;
    }

    if interpolated_sample.is_infinite() {
        return buffer_samples_a;
    }

    interpolated_sample
}

#[cfg(test)]
mod tests {
    use super::*;
    use accsyn_core::math::f32s_are_equal;
    use strum::{EnumCount, IntoEnumIterator};

    #[test]
    fn effect_index_from_i32_returns_saturation_for_0() {
        let result = EffectIndex::from_i32(0);

        assert!(matches!(result, Some(EffectIndex::Saturation)));
    }

    #[test]
    fn effect_index_from_i32_returns_none_for_negative() {
        let result = EffectIndex::from_i32(-1);

        assert!(result.is_none());
    }

    #[test]
    fn effect_index_from_i32_returns_none_for_out_of_range() {
        // Effect Index is a statically set enum it can't wrap i32
        #[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)]
        let result = EffectIndex::from_i32(EffectIndex::COUNT as i32);

        assert!(result.is_none());
    }

    #[test]
    fn extract_parameters_copies_is_enabled() {
        let source = EffectParameters {
            index: AtomicI32::new(0),
            is_enabled: AtomicBool::new(true),
            parameters: [
                NormalizedValue::new(0.5_f32),
                NormalizedValue::new(0.0_f32),
                NormalizedValue::new(0.0_f32),
                NormalizedValue::new(0.0_f32),
            ],
        };

        let result = extract_parameters(&source);

        assert!(result.is_enabled);
    }

    #[test]
    fn extract_parameters_copies_parameters() {
        let source = EffectParameters {
            index: AtomicI32::new(0),
            is_enabled: AtomicBool::new(false),
            parameters: [
                NormalizedValue::new(0.5_f32),
                NormalizedValue::new(0.3_f32),
                NormalizedValue::new(0.7_f32),
                NormalizedValue::new(0.1_f32),
            ],
        };

        let result = extract_parameters(&source);

        assert!(f32s_are_equal(result.parameters[0], 0.5));
        assert!(f32s_are_equal(result.parameters[1], 0.3));
        assert!(f32s_are_equal(result.parameters[2], 0.7));
        assert!(f32s_are_equal(result.parameters[3], 0.1));
    }

    #[test]
    fn effects_process_returns_original_when_all_disabled() {
        let mut effects = Effects::new(48000);
        let params = vec![
            EffectParameters::default(),
            EffectParameters::default(),
            EffectParameters::default(),
            EffectParameters::default(),
        ];
        effects.set_parameters(&params);
        let input = (0.7, -0.5);

        let result = effects.process(input);

        assert!(f32s_are_equal(result.0, 0.7));
        assert!(f32s_are_equal(result.1, -0.5));
    }

    #[test]
    fn effects_process_applies_enabled_effect() {
        let mut effects = Effects::new(48000);
        let mut params = vec![
            EffectParameters::default(),
            EffectParameters::default(),
            EffectParameters::default(),
            EffectParameters::default(),
            EffectParameters::default(),
            EffectParameters::default(),
            EffectParameters::default(),
            EffectParameters::default(),
            EffectParameters::default(),
            EffectParameters::default(),
        ];
        // Enable rectifier with half-wave mode
        params[EffectIndex::Rectifier as usize].is_enabled = AtomicBool::new(true);
        params[EffectIndex::Rectifier as usize].parameters[0] = NormalizedValue::new(0.0_f32); // half-wave
        params[EffectIndex::Rectifier as usize].parameters[1] = NormalizedValue::new(1.0_f32); // 100% blend
        effects.set_parameters(&params);
        let input = (0.5, -0.3);

        let result = effects.process(input);

        // Half-wave rectifier: positive passes, negative becomes 0
        assert!(
            f32s_are_equal(result.0, 0.5),
            "Expected 0.5, Recieved {}",
            result.0
        );
        assert!(
            f32s_are_equal(result.1, 0.0),
            "Expected 0.0, Recieved {}",
            result.1
        );
    }

    /// This is a smoke test that multiple *enabled* effects actually run in sequence — it does
    /// NOT prove chain order, since Clipper (symmetric threshold clamp) and full-wave Rectifier
    /// (abs) algebraically commute for any input: `abs(clip(x)) == clip(abs(x))`. See
    /// `bitcrusher_runs_before_clipper_in_the_processing_chain` below for an order-sensitive pair.
    #[test]
    fn effects_process_chains_multiple_effects() {
        let mut effects = Effects::new(48000);
        let mut params = vec![
            EffectParameters::default(),
            EffectParameters::default(),
            EffectParameters::default(),
            EffectParameters::default(),
            EffectParameters::default(),
            EffectParameters::default(),
            EffectParameters::default(),
        ];
        // Enable rectifier with full-wave mode
        params[EffectIndex::Rectifier as usize].is_enabled = AtomicBool::new(true);
        params[EffectIndex::Rectifier as usize].parameters[0] = NormalizedValue::new(1.0_f32); // full-wave
        params[EffectIndex::Rectifier as usize].parameters[1] = NormalizedValue::new(1.0_f32); // 100% blend

        // Enable clipper with low threshold and no gains
        params[EffectIndex::Clipper as usize].is_enabled = AtomicBool::new(true);
        params[EffectIndex::Clipper as usize].parameters[0] = NormalizedValue::new(0.4_f32); // threshold
        params[EffectIndex::Clipper as usize].parameters[1] = NormalizedValue::new(0.0_f32); // pre_gain
        params[EffectIndex::Clipper as usize].parameters[2] = NormalizedValue::new(0.0_f32); // post_gain
        params[EffectIndex::Clipper as usize].parameters[3] = NormalizedValue::new(0.0_f32); // notch
        effects.set_parameters(&params);
        let input = (0.6, -0.6);

        let result = effects.process(input);

        // First wavefolder (disabled), then clipper (enabled), then rectifier (enabled), then bitcrusher (disabled)
        // Clipper: threshold 0.4 is squared to a 0.16 effective threshold, so 0.6 -> 0.16 and -0.6 -> -0.16
        // Rectifier full-wave: 0.16 stays 0.16, -0.16 becomes 0.16
        assert!(f32s_are_equal(result.0, 0.16));
        assert!(f32s_are_equal(result.1, 0.16));
    }

    /// `EffectIndex::BitCrusher` (3) sits before `EffectIndex::Clipper` (4) in `Effects::new`'s
    /// chain, so the chain always quantizes before clamping. Unlike the Clipper/Rectifier pair
    /// above, `BitCrusher's` floor-based quantizer and Clipper's threshold clamp do NOT commute:
    /// quantizing first can push a sample from just under the threshold to just over it (or vice
    /// versa), so which one runs first changes the result. This pins the chain's actual order
    /// rather than merely proving both effects ran.
    #[test]
    fn bitcrusher_runs_before_clipper_in_the_processing_chain() {
        let mut effects = Effects::new(48000);
        let mut params: Vec<EffectParameters> =
            (0..5).map(|_| EffectParameters::default()).collect();

        // BitCrusher: sample rate reduction off, bit depth reduction 0.8 -> 1.0 - 0.8 = 0.2
        // normalized -> bit depth = 1 + round(0.2 * 11) = 3 (4 quantization levels), 100% wet.
        params[EffectIndex::BitCrusher as usize].is_enabled = AtomicBool::new(true);
        params[EffectIndex::BitCrusher as usize].parameters[0] = NormalizedValue::new(0.0_f32); // sample rate reduction
        params[EffectIndex::BitCrusher as usize].parameters[1] = NormalizedValue::new(0.8_f32); // bit depth reduction
        params[EffectIndex::BitCrusher as usize].parameters[2] = NormalizedValue::new(1.0_f32); // blend

        // Clipper: threshold param 0.55 (squared to a 0.3025 effective threshold), no pre/post gain, no notch.
        params[EffectIndex::Clipper as usize].is_enabled = AtomicBool::new(true);
        params[EffectIndex::Clipper as usize].parameters[0] = NormalizedValue::new(0.55_f32);
        params[EffectIndex::Clipper as usize].parameters[1] = NormalizedValue::new(0.0_f32);
        params[EffectIndex::Clipper as usize].parameters[2] = NormalizedValue::new(0.0_f32);
        params[EffectIndex::Clipper as usize].parameters[3] = NormalizedValue::new(0.0_f32);

        effects.set_parameters(&params);
        let input = (0.6, -0.6);

        let result = effects.process(input);

        // Actual order (BitCrusher then Clipper): 0.6 quantizes to floor(0.6*4)/4 = 0.5, whose
        // magnitude exceeds the clipper's 0.3025 effective threshold (0.55^2) and gets clamped to it.
        //
        // The reversed order (Clipper then BitCrusher) would instead clamp 0.6 to 0.3025 first,
        // then quantize: floor(0.3025*4)/4 = 0.25 — a different result. This test only passes if
        // the chain actually runs BitCrusher before Clipper.
        assert!(
            f32s_are_equal(result.0, 0.3025),
            "Expected 0.3025 (BitCrusher-then-Clipper order), got {}",
            result.0
        );
        assert!(
            f32s_are_equal(result.1, -0.3025),
            "Expected -0.3025 (BitCrusher-then-Clipper order), got {}",
            result.1
        );
    }

    /// Parameter values, per effect, known to audibly change the probe signal used by
    /// `effect_index_positions_correspond_to_the_intended_concrete_effect`. Deliberately NOT
    /// `AudioEffectParameters::default_all`'s shipped UI defaults: several effects are intentionally
    /// inert at their default knob position until a user turns it up (e.g. `WaveFolder`'s
    /// threshold defaults to the maximum, i.e. no folding; `Clipper` treats threshold == 1.0 as
    /// "disabled"; `Gate` treats threshold == 0.0 as "disabled"), so reusing those defaults would
    /// make this test fail for reasons unrelated to chain ordering. Chosen by reading each
    /// effect's own bypass condition in its `process_samples`, not by duplicating its formula.
    /// `Gate`'s Post-Gate Cut (parameters[2]) must be 1.0 here, not 0.0 — it is a direct output
    /// multiplier, so 0.0 would silence every sample and collide with any other effect that also
    /// silences the probe.
    #[allow(clippy::match_same_arms)]
    fn active_parameters_for(index: EffectIndex) -> [f32; PARAMETERS_PER_EFFECT] {
        match index {
            EffectIndex::Saturation => [0.5, 0.7, 0.0, 0.0],
            EffectIndex::Compressor => [0.3, 0.5, 0.8, 1.0],
            EffectIndex::WaveFolder => [0.9, 0.0, 0.0, 0.0],
            EffectIndex::BitCrusher => [0.0, 0.0, 1.0, 0.0],
            EffectIndex::Clipper => [0.3, 0.0, 0.0, 0.0],
            EffectIndex::Gate => [0.3, 1.0, 1.0, 0.0],
            EffectIndex::Rectifier => [1.0, 1.0, 0.0, 0.0],
            EffectIndex::Chorus => [0.5, 0.3, 0.0, 1.0],
            EffectIndex::Flanger => [0.5, 0.3, 0.0, 1.0],
            EffectIndex::Phaser => [0.5, 1.0, 0.0, 0.0],
            EffectIndex::AutoPan => [0.5, 1.0, 0.0, 0.0],
            EffectIndex::Tremolo => [0.5, 1.0, 0.0, 0.0],
            EffectIndex::Delay => [0.7, 0.0, 0.3, 0.0],
            EffectIndex::Reverb => [0.5, 0.3, 0.3, 0.0],
            EffectIndex::Filter => [0.5, 0.5, 0.0, 0.0],
        }
    }

    /// Builds the parameter set `Effects::set_parameters` expects, with every position disabled
    /// except optionally `enabled_index`, which is enabled with its `active_parameters_for` values.
    fn effects_parameters_with_only(enabled_index: Option<EffectIndex>) -> Vec<EffectParameters> {
        EffectIndex::iter()
            .map(|index| {
                let enabled = Some(index) == enabled_index;
                let values = if enabled {
                    active_parameters_for(index)
                } else {
                    [0.0, 0.0, 0.0, 0.0]
                };
                EffectParameters {
                    index: AtomicI32::new(0),
                    is_enabled: AtomicBool::new(enabled),
                    parameters: [
                        NormalizedValue::new(values[0]),
                        NormalizedValue::new(values[1]),
                        NormalizedValue::new(values[2]),
                        NormalizedValue::new(values[3]),
                    ],
                }
            })
            .collect()
    }

    /// Number of samples fed through the chain by `run_sequence_with_only`. Must comfortably
    /// exceed Delay's 2048-sample minimum delay time so its feedback has reached the read pointer
    /// by the end of the sequence (see `active_parameters_for`).
    const PROBE_SEQUENCE_LENGTH: usize = 2_200;

    /// Runs a probe sample sequence through the chain with only `enabled_index` turned on (or
    /// none, for the baseline), long enough for every effect — including delay-line-based ones —
    /// to show a measurable difference from the baseline.
    fn run_sequence_with_only(enabled_index: Option<EffectIndex>) -> Vec<(f32, f32)> {
        let mut effects = Effects::new(48_000);
        effects.set_parameters(&effects_parameters_with_only(enabled_index));

        (0..PROBE_SEQUENCE_LENGTH)
            .map(|i| {
                // Cycle a short periodic waveform rather than letting the angle grow unboundedly
                // over thousands of samples, which would lose f32 precision.
                #[allow(clippy::cast_precision_loss)]
                let t = (i % 63) as f32 * 0.1;
                effects.process((0.6 * t.sin(), 0.6 * (t + 1.0).cos()))
            })
            .collect()
    }

    /// Structural regression test for `Effects::new`'s hand-maintained chain order: it must have
    /// exactly one entry per `EffectIndex` variant, and each position's concrete effect must
    /// actually be the one that `EffectIndex` at that position claims. Rather than duplicating
    /// each effect's formula here (which its own module's tests already cover), this enables
    /// each position alone (see `active_parameters_for`) and checks that doing so (a) changes the
    /// output from the all-disabled baseline, and (b) produces an output sequence no other
    /// position also produces — either would indicate `Effects::new`'s vec has drifted out of
    /// sync with `EffectIndex`'s declared order (a swap, duplicate, or missing entry).
    #[test]
    fn effect_index_positions_correspond_to_the_intended_concrete_effect() {
        assert_eq!(
            Effects::new(48_000).effects.len(),
            EffectIndex::COUNT,
            "Effects::new's chain must have exactly one entry per EffectIndex variant"
        );
        assert_eq!(
            Parameters::default_all().len(),
            EffectIndex::COUNT,
            "AudioEffectParameters::default_all must cover exactly one entry per EffectIndex variant"
        );

        let baseline = run_sequence_with_only(None);
        let mut outputs_by_position = Vec::new();

        for index in EffectIndex::iter() {
            let output = run_sequence_with_only(Some(index));
            assert_ne!(
                output, baseline,
                "enabling only {index} with its known-active parameters produced no change from \
                 the all-disabled baseline"
            );
            outputs_by_position.push((index, output));
        }

        for i in 0..outputs_by_position.len() {
            for j in (i + 1)..outputs_by_position.len() {
                let (index_a, output_a) = &outputs_by_position[i];
                let (index_b, output_b) = &outputs_by_position[j];
                assert_ne!(
                    output_a, output_b,
                    "enabling only {index_a} and enabling only {index_b} produced identical \
                     output sequences"
                );
            }
        }
    }

    #[test]
    fn dry_wet_blend_returns_correct_blend_for_arbitrary_values() {
        let samples = (0.1234, -0.9876);
        let rectified_samples = (1.0, -1.0);
        let blend_amount = 0.75;
        let expected_values = (0.971_103, -1.301_818);

        let result = wet_dry_blend(samples, rectified_samples, blend_amount);

        assert!(
            f32s_are_equal(result.0, expected_values.0),
            "Expected {}, Recieved {}",
            expected_values.0,
            result.0
        );
        assert!(
            f32s_are_equal(result.1, expected_values.1),
            "Expected {}, Recieved {}",
            expected_values.1,
            result.1
        );
    }

    #[test]
    fn dry_wet_blend_returns_correct_blend_for_max_min_values() {
        let samples = (1.0, -1.0);
        let rectified_samples = (-1.0, 1.0);
        let blend_amount = 1.0;
        let expected_values = (-1.0, 1.0);

        let result = wet_dry_blend(samples, rectified_samples, blend_amount);

        assert!(
            f32s_are_equal(result.0, expected_values.0),
            "Expected {}, Recieved {}",
            expected_values.0,
            result.0
        );
        assert!(
            f32s_are_equal(result.1, expected_values.1),
            "Expected {}, Recieved {}",
            expected_values.1,
            result.1
        );
    }

    #[test]
    fn dry_wet_blend_returns_correctly_handles_zeros() {
        let samples = (1.0, -1.0);
        let rectified_samples = (0.0, 0.0);
        let blend_amount = 0.0;
        let expected_values = (1.0, -1.0);

        let result = wet_dry_blend(samples, rectified_samples, blend_amount);

        assert!(
            f32s_are_equal(result.0, expected_values.0),
            "Expected {}, Recieved {}",
            expected_values.0,
            result.0
        );
        assert!(
            f32s_are_equal(result.1, expected_values.1),
            "Expected {}, Recieved {}",
            expected_values.1,
            result.1
        );
    }

    #[test]
    fn interpolate_samples_blends_at_fractional_index() {
        let buffer_samples_a = (0.0, 1.0);
        let buffer_samples_b = (1.0, 0.0);

        let result_quarter = interpolate_samples(buffer_samples_a, buffer_samples_b, 0.25);
        let result_half = interpolate_samples(buffer_samples_a, buffer_samples_b, 0.5);
        let result_three_quarter = interpolate_samples(buffer_samples_a, buffer_samples_b, 0.75);

        let expected_quarter = (0.25, 0.75);
        assert!(
            f32s_are_equal(result_quarter.0, expected_quarter.0),
            "Expected {}, got {:?}",
            expected_quarter.0,
            result_quarter.0
        );
        assert!(
            f32s_are_equal(result_quarter.1, expected_quarter.1),
            "Expected {}, got {:?}",
            expected_quarter.1,
            result_quarter.1
        );
        let expected_half = (0.5, 0.5);
        assert!(
            f32s_are_equal(result_half.0, expected_half.0),
            "Expected {}, got {:?}",
            expected_half.0,
            result_half.0
        );
        assert!(
            f32s_are_equal(result_half.1, expected_half.1),
            "Expected {}, got {:?}",
            expected_half.1,
            result_half.1
        );
        let expected_three_quarter = (0.75, 0.25);
        assert!(
            f32s_are_equal(result_three_quarter.0, expected_three_quarter.0),
            "Expected {}, got {:?}",
            expected_three_quarter.0,
            result_three_quarter.0
        );
        assert!(
            f32s_are_equal(result_three_quarter.1, expected_three_quarter.1),
            "Expected {}, got {:?}",
            expected_three_quarter.1,
            result_three_quarter.1
        );
    }

    #[test]
    fn interpolate_samples_returns_first_sample_at_zero_fractional_index() {
        let buffer_samples_a = (0.3, -0.6);
        let buffer_samples_b = (0.9, 0.2);

        let result = interpolate_samples(buffer_samples_a, buffer_samples_b, 0.0);

        assert!(f32s_are_equal(result.0, buffer_samples_a.0));
        assert!(f32s_are_equal(result.1, buffer_samples_a.1));
    }

    #[test]
    fn interpolate_samples_returns_second_sample_at_one_fractional_index() {
        let buffer_samples_a = (0.3, -0.6);
        let buffer_samples_b = (0.9, 0.2);

        let result = interpolate_samples(buffer_samples_a, buffer_samples_b, 1.0);

        assert!(f32s_are_equal(result.0, buffer_samples_b.0));
        assert!(f32s_are_equal(result.1, buffer_samples_b.1));
    }

    #[test]
    fn interpolate_samples_falls_back_to_first_sample_when_result_would_be_nan() {
        let buffer_samples_a = (0.3, -0.6);
        let buffer_samples_b = (f32::NAN, f32::NAN);

        let result = interpolate_samples(buffer_samples_a, buffer_samples_b, 0.5);

        assert!(f32s_are_equal(result.0, buffer_samples_a.0));
        assert!(f32s_are_equal(result.1, buffer_samples_a.1));
    }

    #[test]
    fn interpolate_samples_falls_back_to_first_sample_when_result_would_be_infinite() {
        let buffer_samples_a = (0.3, -0.6);
        let buffer_samples_b = (f32::INFINITY, f32::NEG_INFINITY);

        let result = interpolate_samples(buffer_samples_a, buffer_samples_b, 0.5);

        assert!(f32s_are_equal(result.0, buffer_samples_a.0));
        assert!(f32s_are_equal(result.1, buffer_samples_a.1));
    }
}
