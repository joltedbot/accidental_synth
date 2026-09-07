use strum_macros::{Display, EnumCount, EnumIter, FromRepr};

/// Index identifying each available audio effect type.
#[derive(Debug, Display, Clone, Copy, EnumCount, EnumIter, FromRepr, Eq, PartialEq, Hash)]
#[repr(i32)]
pub enum EffectIndex {
    /// Soft saturation distortion effect.
    #[strum(to_string = "saturation")]
    Saturation,
    /// Dynamic range compressor effect.
    #[strum(to_string = "compressor")]
    Compressor,
    /// Wavefolder distortion effect.
    #[strum(to_string = "wavefolder")]
    WaveFolder,
    /// Bit-shifting digital distortion effect.
    #[strum(to_string = "bitcrusher")]
    BitCrusher,
    /// Hard clipper distortion effect.
    #[strum(to_string = "clipper")]
    Clipper,
    /// Gate Clipping effect.
    #[strum(to_string = "gate")]
    Gate,
    /// Full-wave rectifier distortion effect.
    #[strum(to_string = "rectifier")]
    Rectifier,
    /// Stereo Chorus effect.
    #[strum(to_string = "chorus")]
    Chorus,
    /// Flanger effect.
    #[strum(to_string = "flanger")]
    Flanger,
    /// Phaser effect.
    #[strum(to_string = "phaser")]
    Phaser,
    /// Automatic stereo panning effect.
    #[strum(to_string = "autopan")]
    AutoPan,
    /// Amplitude tremolo modulation effect.
    #[strum(to_string = "tremolo")]
    Tremolo,
    /// Stereo delay effect with phaser delay mode.
    #[strum(to_string = "delay")]
    Delay,
    /// Reverb effect
    #[strum(to_string = "reverb")]
    Reverb,
    /// Multi-mode utility filter effect (lowpass/highpass/bandpass/notch).
    #[strum(to_string = "filter")]
    Filter,
}

impl EffectIndex {
    /// Converts an i32 index to the corresponding effect variant.
    #[must_use]
    pub fn from_i32(index: i32) -> Option<Self> {
        Self::from_repr(index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use strum::{EnumCount as StrumEnumCount, IntoEnumIterator};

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
