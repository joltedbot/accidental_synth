use crate::defaults::Defaults;
use std::string::ToString;
use strum::IntoEnumIterator;
use strum_macros::{Display, EnumCount, EnumIter, FromRepr};

/// Number of adjustable parameters per audio effect.
pub const PARAMETERS_PER_EFFECT: usize = 4;

/// Trait for audio effects that process stereo sample pairs.
pub trait AudioEffect {
    /// Processes a stereo sample pair through the effect and returns the result.
    fn process_samples(&mut self, samples: (f32, f32), effect: &EffectParameters) -> (f32, f32);
}

/// Index identifying each available audio effect type.
#[derive(Debug, Display, Clone, Copy, EnumCount, EnumIter, FromRepr, Eq, PartialEq, Hash)]
#[repr(i32)]
pub enum EffectIndex {
    /// Soft saturation distortion effect.
    #[strum(to_string = "Saturation")]
    Saturation,
    /// Dynamic range compressor effect.
    #[strum(to_string = "Colour Compressor")]
    Compressor,
    /// Wavefolder distortion effect.
    #[strum(to_string = "Wave Folder")]
    WaveFolder,
    /// Bit-shifting digital distortion effect.
    #[strum(to_string = "Bit Crusher")]
    BitCrusher,
    /// Hard clipper distortion effect.
    #[strum(to_string = "Clipper")]
    Clipper,
    /// Gate Clipping effect.
    #[strum(to_string = "Gate Clipping")]
    Gate,
    /// Full-wave rectifier distortion effect.
    #[strum(to_string = "Wave Rectifier")]
    Rectifier,
    /// Stereo Chorus effect.
    #[strum(to_string = "Chorus")]
    Chorus,
    /// Flanger effect.
    #[strum(to_string = "Flanger")]
    Flanger,
    /// Phaser effect.
    #[strum(to_string = "Phaser")]
    Phaser,
    /// Automatic stereo panning effect.
    #[strum(to_string = "Auto-Pan")]
    AutoPan,
    /// Amplitude tremolo modulation effect.
    #[strum(to_string = "Tremolo")]
    Tremolo,
    /// Stereo delay effect with feedback.
    #[strum(to_string = "Delay")]
    Delay,
    /// Multi-mode utility filter effect (lowpass/highpass/bandpass/notch).
    #[strum(to_string = "Utility Filter")]
    Filter,
}

impl EffectIndex {
    /// Converts an i32 index to the corresponding effect variant.
    #[must_use]
    pub fn from_i32(index: i32) -> Option<Self> {
        Self::from_repr(index)
    }
}

/// Runtime parameters for a single audio effect instance.
#[derive(Debug, Clone)]
pub struct EffectParameters {
    /// Effect Name
    pub name: String,
    /// Whether this effect is currently active in the signal chain.
    pub is_enabled: bool,
    /// The effect's adjustable parameter values.
    pub parameters: Vec<f32>,
}

impl EffectParameters {
    /// Creates default parameters for all effect types.
    #[must_use]
    #[allow(clippy::too_many_lines)]
    pub fn default_all() -> Vec<Self> {
        let mut effect_parameters = Vec::new();

        for effect in EffectIndex::iter() {
            match effect {
                EffectIndex::WaveFolder => {
                    effect_parameters.push(EffectParameters {
                        name: effect.to_string(),
                        is_enabled: false,
                        parameters: Defaults::EFFECT_PARAMETERS.to_vec(),
                    });
                }
                EffectIndex::Saturation => {
                    effect_parameters.push(EffectParameters {
                        name: effect.to_string(),
                        is_enabled: false,
                        parameters: Defaults::SATURATION_PARAMETERS.to_vec(),
                    });
                }
                EffectIndex::Clipper => {
                    effect_parameters.push(EffectParameters {
                        name: effect.to_string(),
                        is_enabled: false,
                        parameters: Defaults::CLIPPER_PARAMETERS.to_vec(),
                    });
                }
                EffectIndex::Gate => {
                    effect_parameters.push(EffectParameters {
                        name: effect.to_string(),
                        is_enabled: false,
                        parameters: Defaults::GATE_PARAMETERS.to_vec(),
                    });
                }
                EffectIndex::Compressor => {
                    effect_parameters.push(EffectParameters {
                        name: effect.to_string(),
                        is_enabled: false,
                        parameters: Defaults::COMPRESSOR_PARAMETERS.to_vec(),
                    });
                }
                EffectIndex::BitCrusher => {
                    effect_parameters.push(EffectParameters {
                        name: effect.to_string(),
                        is_enabled: false,
                        parameters: Defaults::BITCRUSHER_PARAMETERS.to_vec(),
                    });
                }
                EffectIndex::Rectifier => {
                    effect_parameters.push(EffectParameters {
                        name: effect.to_string(),
                        is_enabled: false,
                        parameters: Defaults::RECTIFIER_PARAMETERS.to_vec(),
                    });
                }
                EffectIndex::Chorus => {
                    effect_parameters.push(EffectParameters {
                        name: effect.to_string(),
                        is_enabled: false,
                        parameters: Defaults::CHORUS_PARAMETERS.to_vec(),
                    });
                }
                EffectIndex::Flanger => {
                    effect_parameters.push(EffectParameters {
                        name: effect.to_string(),
                        is_enabled: false,
                        parameters: Defaults::FLANGER_PARAMETERS.to_vec(),
                    });
                }
                EffectIndex::Phaser => {
                    effect_parameters.push(EffectParameters {
                        name: effect.to_string(),
                        is_enabled: false,
                        parameters: Defaults::PHASER_PARAMETERS.to_vec(),
                    });
                }
                EffectIndex::AutoPan => {
                    effect_parameters.push(EffectParameters {
                        name: effect.to_string(),
                        is_enabled: false,
                        parameters: Defaults::AUTOPAN_PARAMETERS.to_vec(),
                    });
                }
                EffectIndex::Tremolo => {
                    effect_parameters.push(EffectParameters {
                        name: effect.to_string(),
                        is_enabled: false,
                        parameters: Defaults::TREMOLO_PARAMETERS.to_vec(),
                    });
                }
                EffectIndex::Delay => {
                    effect_parameters.push(EffectParameters {
                        name: effect.to_string(),
                        is_enabled: false,
                        parameters: Defaults::DELAY_PARAMETERS.to_vec(),
                    });
                }
                EffectIndex::Filter => {
                    effect_parameters.push(EffectParameters {
                        name: effect.to_string(),
                        is_enabled: false,
                        parameters: Defaults::FILTER_PARAMETERS.to_vec(),
                    });
                }
            }
        }

        effect_parameters
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use strum::EnumCount as StrumEnumCount;

    #[test]
    fn default_all_returns_one_entry_per_effect_index_in_declaration_order() {
        let defaults = EffectParameters::default_all();
        let indices: Vec<EffectIndex> = EffectIndex::iter().collect();

        assert_eq!(defaults.len(), indices.len());
        assert_eq!(defaults.len(), EffectIndex::COUNT);

        for (position, (entry, index)) in defaults.iter().zip(indices.iter()).enumerate() {
            assert_eq!(
                entry.name,
                index.to_string(),
                "position {position}: entry name did not match its EffectIndex variant"
            );
            assert_eq!(
                entry.parameters.len(),
                PARAMETERS_PER_EFFECT,
                "position {position} ({}): wrong parameter count",
                entry.name
            );
            assert!(
                !entry.is_enabled,
                "position {position} ({}): default_all should ship every effect disabled",
                entry.name
            );
        }
    }

    #[test]
    fn effect_index_from_i32_round_trips_every_valid_discriminant() {
        for index in EffectIndex::iter() {
            let discriminant = index as i32;
            assert_eq!(EffectIndex::from_i32(discriminant), Some(index));
        }
    }

    #[test]
    fn effect_index_from_i32_rejects_out_of_range_discriminants() {
        assert_eq!(EffectIndex::from_i32(-1), None);
        #[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)]
        let past_last_index = EffectIndex::COUNT as i32;
        assert_eq!(EffectIndex::from_i32(past_last_index), None);
    }
}
