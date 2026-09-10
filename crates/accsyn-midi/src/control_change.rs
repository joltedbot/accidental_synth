use accsyn_core::midi_events::{CC, FxCC};

/// Maps a MIDI CC number and value to the corresponding synthesizer [`CC`] variant.
pub(crate) fn get_supported_input_cc_from_cc_number(cc_number: u8, cc_value: u8) -> Option<CC> {
    match cc_number {
        1 => Some(CC::ModWheel(cc_value)),
        3 => Some(CC::VelocityCurve(cc_value)),
        5 => Some(CC::PitchBendRange(cc_value)),
        7 => Some(CC::Volume(cc_value)),
        8 => Some(CC::Mute(cc_value)),
        10 => Some(CC::Balance(cc_value)),
        12 => Some(CC::SubOscillatorShapeParameter1(cc_value)),
        13 => Some(CC::SubOscillatorShapeParameter2(cc_value)),
        14 => Some(CC::Oscillator1ShapeParameter1(cc_value)),
        15 => Some(CC::Oscillator1ShapeParameter2(cc_value)),
        16 => Some(CC::Oscillator2ShapeParameter1(cc_value)),
        17 => Some(CC::Oscillator2ShapeParameter2(cc_value)),
        18 => Some(CC::Oscillator3ShapeParameter1(cc_value)),
        19 => Some(CC::Oscillator3ShapeParameter2(cc_value)),
        20 => Some(CC::OscillatorKeySyncEnabled(cc_value)),
        21 => Some(CC::SubOscillatorPitchEnvelopeAmount(cc_value)),
        22 => Some(CC::Oscillator1PitchEnvelopeAmount(cc_value)),
        23 => Some(CC::Oscillator2PitchEnvelopeAmount(cc_value)),
        24 => Some(CC::Oscillator3PitchEnvelopeAmount(cc_value)),
        25 => Some(CC::PitchEnvelopeAttackTime(cc_value)),
        26 => Some(CC::PitchEnvelopeDecayTime(cc_value)),
        27 => Some(CC::PitchEnvelopeSustainLevel(cc_value)),
        28 => Some(CC::PitchEnvelopeReleaseTime(cc_value)),
        29 => Some(CC::PitchEnvelopeInverted(cc_value)),
        37 => Some(CC::PortamentoTime(cc_value)),
        38 => Some(CC::OscillatorHardSync(cc_value)),
        40 => Some(CC::SubOscillatorShape(cc_value)),
        41 => Some(CC::Oscillator1Shape(cc_value)),
        42 => Some(CC::Oscillator2Shape(cc_value)),
        43 => Some(CC::Oscillator3Shape(cc_value)),
        44 => Some(CC::SubOscillatorCourseTune(cc_value)),
        45 => Some(CC::Oscillator1CourseTune(cc_value)),
        46 => Some(CC::Oscillator2CourseTune(cc_value)),
        47 => Some(CC::Oscillator3CourseTune(cc_value)),
        48 => Some(CC::SubOscillatorFineTune(cc_value)),
        49 => Some(CC::Oscillator1FineTune(cc_value)),
        50 => Some(CC::Oscillator2FineTune(cc_value)),
        51 => Some(CC::Oscillator3FineTune(cc_value)),
        52 => Some(CC::SubOscillatorLevel(cc_value)),
        53 => Some(CC::Oscillator1Level(cc_value)),
        54 => Some(CC::Oscillator2Level(cc_value)),
        55 => Some(CC::Oscillator3Level(cc_value)),
        56 => Some(CC::SubOscillatorMute(cc_value)),
        57 => Some(CC::Oscillator1Mute(cc_value)),
        58 => Some(CC::Oscillator2Mute(cc_value)),
        59 => Some(CC::Oscillator3Mute(cc_value)),
        60 => Some(CC::SubOscillatorBalance(cc_value)),
        61 => Some(CC::Oscillator1Balance(cc_value)),
        62 => Some(CC::Oscillator2Balance(cc_value)),
        63 => Some(CC::Oscillator3Balance(cc_value)),
        64 => Some(CC::SustainPedal(cc_value)),
        65 => Some(CC::PortamentoEnabled(cc_value)),
        66 => Some(CC::SubOscillatorClipBoost(cc_value)),
        67 => Some(CC::Oscillator1ClipBoost(cc_value)),
        68 => Some(CC::Oscillator2ClipBoost(cc_value)),
        69 => Some(CC::Oscillator3ClipBoost(cc_value)),
        70 => Some(CC::FilterPoles(cc_value)),
        71 => Some(CC::FilterResonance(cc_value)),
        72 => Some(CC::AmpEGReleaseTime(cc_value)),
        73 => Some(CC::AmpEGAttackTime(cc_value)),
        74 => Some(CC::FilterCutoff(cc_value)),
        75 => Some(CC::AmpEGDecayTime(cc_value)),
        79 => Some(CC::AmpEGSustainLevel(cc_value)),
        80 => Some(CC::AmpEGInverted(cc_value)),
        85 => Some(CC::FilterEnvelopeAttackTime(cc_value)),
        86 => Some(CC::FilterEnvelopeDecayTime(cc_value)),
        87 => Some(CC::FilterEnvelopeSustainLevel(cc_value)),
        88 => Some(CC::FilterEnvelopeReleaseTime(cc_value)),
        89 => Some(CC::FilterEnvelopeInverted(cc_value)),
        90 => Some(CC::FilterEnvelopeAmount(cc_value)),
        91 => Some(CC::KeyTrackingAmount(cc_value)),
        100 => Some(CC::ModWheelLFOKeySync(cc_value)),
        101 => Some(CC::ModWheelLFOClockSync(cc_value)),
        102 => Some(CC::ModWheelLFOFrequency(cc_value)),
        103 => Some(CC::ModWheelLFOCenterValue(cc_value)),
        104 => Some(CC::ModWheelLFORange(cc_value)),
        105 => Some(CC::ModWheelLFOWaveShape(cc_value)),
        106 => Some(CC::ModWheelLFOPhase(cc_value)),
        107 => Some(CC::ModWheelLFOReset),
        108 => Some(CC::FilterModLFOFrequency(cc_value)),
        109 => Some(CC::FilterModLFOAmount(cc_value)),
        110 => Some(CC::FilterModLFOWaveShape(cc_value)),
        111 => Some(CC::FilterModLFOPhase(cc_value)),
        112 => Some(CC::FilterModLFOReset),
        113 => Some(CC::FilterModLFOClockSync(cc_value)),
        114 => Some(CC::FilterModLFOKeySync(cc_value)),
        123 => Some(CC::AllNotesOff),
        _ => {
            log::debug!(target: "midi::cc", "Unmapped CC number: {cc_number}, value: {cc_value}");
            None
        }
    }
}

pub(crate) fn get_supported_effects_cc_from_cc_number(cc_number: u8, cc_value: u8) -> Option<FxCC> {
    match cc_number {
        1 => Some(FxCC::SaturationEnabled(cc_value)),
        2 => Some(FxCC::SaturationParam1(cc_value)),
        3 => Some(FxCC::SaturationParam2(cc_value)),
        4 => Some(FxCC::SaturationParam3(cc_value)),
        5 => Some(FxCC::SaturationParam4(cc_value)),
        7 => Some(FxCC::CompressorEnabled(cc_value)),
        8 => Some(FxCC::CompressorParam1(cc_value)),
        9 => Some(FxCC::CompressorParam2(cc_value)),
        10 => Some(FxCC::CompressorParam3(cc_value)),
        11 => Some(FxCC::CompressorParam4(cc_value)),
        13 => Some(FxCC::WaveFolderEnabled(cc_value)),
        14 => Some(FxCC::WaveFolderParam1(cc_value)),
        15 => Some(FxCC::WaveFolderParam2(cc_value)),
        16 => Some(FxCC::WaveFolderParam3(cc_value)),
        17 => Some(FxCC::WaveFolderParam4(cc_value)),
        19 => Some(FxCC::BitCrusherEnabled(cc_value)),
        20 => Some(FxCC::BitCrusherParam1(cc_value)),
        21 => Some(FxCC::BitCrusherParam2(cc_value)),
        22 => Some(FxCC::BitCrusherParam3(cc_value)),
        23 => Some(FxCC::BitCrusherParam4(cc_value)),
        25 => Some(FxCC::ClipperEnabled(cc_value)),
        26 => Some(FxCC::ClipperParam1(cc_value)),
        27 => Some(FxCC::ClipperParam2(cc_value)),
        28 => Some(FxCC::ClipperParam3(cc_value)),
        29 => Some(FxCC::ClipperParam4(cc_value)),
        31 => Some(FxCC::GateEnabled(cc_value)),
        32 => Some(FxCC::GateParam1(cc_value)),
        33 => Some(FxCC::GateParam2(cc_value)),
        34 => Some(FxCC::GateParam3(cc_value)),
        35 => Some(FxCC::GateParam4(cc_value)),
        37 => Some(FxCC::WaveRectifierEnabled(cc_value)),
        38 => Some(FxCC::WaveRectifierParam1(cc_value)),
        39 => Some(FxCC::WaveRectifierParam2(cc_value)),
        40 => Some(FxCC::WaveRectifierParam3(cc_value)),
        41 => Some(FxCC::WaveRectifierParam4(cc_value)),
        43 => Some(FxCC::ChorusEnabled(cc_value)),
        44 => Some(FxCC::ChorusParam1(cc_value)),
        45 => Some(FxCC::ChorusParam2(cc_value)),
        46 => Some(FxCC::ChorusParam3(cc_value)),
        47 => Some(FxCC::ChorusParam4(cc_value)),
        49 => Some(FxCC::FlangerEnabled(cc_value)),
        50 => Some(FxCC::FlangerParam1(cc_value)),
        51 => Some(FxCC::FlangerParam2(cc_value)),
        52 => Some(FxCC::FlangerParam3(cc_value)),
        53 => Some(FxCC::FlangerParam4(cc_value)),
        55 => Some(FxCC::PhaserEnabled(cc_value)),
        56 => Some(FxCC::PhaserParam1(cc_value)),
        57 => Some(FxCC::PhaserParam2(cc_value)),
        58 => Some(FxCC::PhaserParam3(cc_value)),
        59 => Some(FxCC::PhaserParam4(cc_value)),
        61 => Some(FxCC::AutoPanEnabled(cc_value)),
        62 => Some(FxCC::AutoPanParam1(cc_value)),
        63 => Some(FxCC::AutoPanParam2(cc_value)),
        64 => Some(FxCC::AutoPanParam3(cc_value)),
        65 => Some(FxCC::AutoPanParam4(cc_value)),
        67 => Some(FxCC::TremoloEnabled(cc_value)),
        68 => Some(FxCC::TremoloParam1(cc_value)),
        69 => Some(FxCC::TremoloParam2(cc_value)),
        70 => Some(FxCC::TremoloParam3(cc_value)),
        71 => Some(FxCC::TremoloParam4(cc_value)),
        73 => Some(FxCC::DelayEnabled(cc_value)),
        74 => Some(FxCC::DelayParam1(cc_value)),
        75 => Some(FxCC::DelayParam2(cc_value)),
        76 => Some(FxCC::DelayParam3(cc_value)),
        77 => Some(FxCC::DelayParam4(cc_value)),
        79 => Some(FxCC::ReverbEnabled(cc_value)),
        80 => Some(FxCC::ReverbParam1(cc_value)),
        81 => Some(FxCC::ReverbParam2(cc_value)),
        82 => Some(FxCC::ReverbParam3(cc_value)),
        83 => Some(FxCC::ReverbParam4(cc_value)),
        85 => Some(FxCC::FilterEnabled(cc_value)),
        86 => Some(FxCC::FilterParam1(cc_value)),
        87 => Some(FxCC::FilterParam2(cc_value)),
        88 => Some(FxCC::FilterParam3(cc_value)),
        89 => Some(FxCC::FilterParam4(cc_value)),
        _ => {
            log::debug!(target: "midi::fxcc", "Unmapped effects CC number: {cc_number}, value: {cc_value}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_supported_cc_returns_some_for_known_ccs() {
        assert_eq!(
            get_supported_input_cc_from_cc_number(1, 64),
            Some(CC::ModWheel(64))
        );
        assert_eq!(
            get_supported_input_cc_from_cc_number(74, 100),
            Some(CC::FilterCutoff(100))
        );
        assert_eq!(
            get_supported_input_cc_from_cc_number(107, 0),
            Some(CC::ModWheelLFOReset)
        );
        assert_eq!(
            get_supported_input_cc_from_cc_number(123, 0),
            Some(CC::AllNotesOff)
        );
    }

    #[test]
    fn get_supported_cc_returns_none_for_out_of_range_cc_number() {
        assert_eq!(get_supported_input_cc_from_cc_number(200, 127), None);
    }
}
