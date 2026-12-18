use accsyn_core::midi_events::{CC, FxCC};

/// Maps a MIDI CC number and value to the corresponding synthesizer [`CC`] variant.
#[allow(clippy::too_many_lines)]
pub(crate) fn get_supported_input_cc_from_cc_number(cc_number: u8, cc_value: u8) -> Option<CC> {
    match cc_number {
        1 => Some(CC::ModWheel(cc_value)),
        3 => Some(CC::VelocityCurve(cc_value)),
        5 => Some(CC::PitchBendRange(cc_value)),
        6 => Some(CC::SubOscillatorShapeParameter3(cc_value)),
        7 => Some(CC::Volume(cc_value)),
        8 => Some(CC::Mute(cc_value)),
        9 => Some(CC::Oscillator1ShapeParameter3(cc_value)),
        10 => Some(CC::Balance(cc_value)),
        11 => Some(CC::Oscillator2ShapeParameter3(cc_value)),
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
        25 => Some(CC::Envelope1AttackTime(cc_value)),
        26 => Some(CC::Envelope1DecayTime(cc_value)),
        27 => Some(CC::Envelope1SustainLevel(cc_value)),
        28 => Some(CC::Envelope1ReleaseTime(cc_value)),
        29 => Some(CC::Envelope1Inverted(cc_value)),
        30 => Some(CC::Envelope2AttackTime(cc_value)),
        31 => Some(CC::Envelope2DecayTime(cc_value)),
        32 => Some(CC::Envelope2SustainLevel(cc_value)),
        33 => Some(CC::Envelope2ReleaseTime(cc_value)),
        34 => Some(CC::Envelope2Inverted(cc_value)),
        35 => Some(CC::Envelope2Legato(cc_value)),
        36 => Some(CC::Envelope1Legato(cc_value)),
        37 => Some(CC::PortamentoTime(cc_value)),
        38 => Some(CC::OscillatorHardSync(cc_value)),
        39 => Some(CC::Oscillator3ShapeParameter3(cc_value)),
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
        72 => Some(CC::AmpEnvelopeReleaseTime(cc_value)),
        73 => Some(CC::AmpEnvelopeAttackTime(cc_value)),
        74 => Some(CC::FilterCutoff(cc_value)),
        75 => Some(CC::AmpEnvelopeDecayTime(cc_value)),
        76 => Some(CC::VibratoModSource(cc_value)),
        77 => Some(CC::FilterCutoffModSource(cc_value)),
        78 => Some(CC::OscPitchModSource(cc_value)),
        79 => Some(CC::AmpEnvelopeSustainLevel(cc_value)),
        80 => Some(CC::AmpEnvelopeInverted(cc_value)),
        81 => Some(CC::OscClipperBoostModSource(cc_value)),
        82 => Some(CC::OscShapeSpecificModSource(cc_value)),
        83 => Some(CC::SampleAndHoldInputModSource(cc_value)),
        84 => Some(CC::SampleAndHoldClockModSource(cc_value)),
        85 => Some(CC::FilterEnvelopeAttackTime(cc_value)),
        86 => Some(CC::FilterEnvelopeDecayTime(cc_value)),
        87 => Some(CC::FilterEnvelopeSustainLevel(cc_value)),
        88 => Some(CC::FilterEnvelopeReleaseTime(cc_value)),
        89 => Some(CC::FilterEnvelopeInverted(cc_value)),
        90 => Some(CC::FilterEnvelopeAmount(cc_value)),
        91 => Some(CC::KeyTrackingAmount(cc_value)),
        92 => Some(CC::LFO2Frequency(cc_value)),
        93 => Some(CC::LFO2WaveShape(cc_value)),
        94 => Some(CC::LFO2Phase(cc_value)),
        95 => Some(CC::LFO2Reset),
        96 => Some(CC::LFO2ClockSync(cc_value)),
        97 => Some(CC::LFO2KeySync(cc_value)),
        98 => Some(CC::LFO2Range(cc_value)),
        99 => Some(CC::LFO2CenterValue(cc_value)),
        100 => Some(CC::VibratoLFOKeySync(cc_value)),
        101 => Some(CC::VibratoLFOClockSync(cc_value)),
        102 => Some(CC::VibratoLFOFrequency(cc_value)),
        103 => Some(CC::VibratoLFOCenterValue(cc_value)),
        104 => Some(CC::VibratoLFORange(cc_value)),
        105 => Some(CC::VibratoLFOWaveShape(cc_value)),
        106 => Some(CC::VibratoLFOPhase(cc_value)),
        107 => Some(CC::VibratoLFOReset),
        108 => Some(CC::LFO1Frequency(cc_value)),
        109 => Some(CC::FilterModAmount(cc_value)),
        110 => Some(CC::LFO1WaveShape(cc_value)),
        111 => Some(CC::LFO1Phase(cc_value)),
        112 => Some(CC::LFO1Reset),
        113 => Some(CC::LFO1ClockSync(cc_value)),
        114 => Some(CC::LFO1KeySync(cc_value)),
        115 => Some(CC::LFO1Range(cc_value)),
        116 => Some(CC::LFO1CenterValue(cc_value)),
        117 => Some(CC::AmpEnvelopeLegato(cc_value)),
        118 => Some(CC::FilterEnvelopeLegato(cc_value)),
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
            Some(CC::VibratoLFOReset)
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

    // Every effect owns a 6-CC block: `enabled`, four params, one unused separator. The blocks run
    // in `EffectIndex` order from CC 1 (Saturation `enabled`) to CC 89 (Filter param 4). Deriving
    // the expected variant for every number in that range pins all 75 mapped arms against a
    // transposition or wrong-variant copy-paste between two mapped arms (the failure mode AGENTS.md
    // documents for effect-derivation code), not just that they map to *something*.
    #[test]
    #[allow(clippy::too_many_lines)]
    fn get_supported_effects_cc_maps_every_number_in_every_block_to_the_right_variant() {
        type Ctor = fn(u8) -> FxCC;
        // (enabled, [param1, param2, param3, param4]) per effect, in EffectIndex order.
        let blocks: [(Ctor, [Ctor; 4]); 15] = [
            (
                FxCC::SaturationEnabled,
                [
                    FxCC::SaturationParam1,
                    FxCC::SaturationParam2,
                    FxCC::SaturationParam3,
                    FxCC::SaturationParam4,
                ],
            ),
            (
                FxCC::CompressorEnabled,
                [
                    FxCC::CompressorParam1,
                    FxCC::CompressorParam2,
                    FxCC::CompressorParam3,
                    FxCC::CompressorParam4,
                ],
            ),
            (
                FxCC::WaveFolderEnabled,
                [
                    FxCC::WaveFolderParam1,
                    FxCC::WaveFolderParam2,
                    FxCC::WaveFolderParam3,
                    FxCC::WaveFolderParam4,
                ],
            ),
            (
                FxCC::BitCrusherEnabled,
                [
                    FxCC::BitCrusherParam1,
                    FxCC::BitCrusherParam2,
                    FxCC::BitCrusherParam3,
                    FxCC::BitCrusherParam4,
                ],
            ),
            (
                FxCC::ClipperEnabled,
                [
                    FxCC::ClipperParam1,
                    FxCC::ClipperParam2,
                    FxCC::ClipperParam3,
                    FxCC::ClipperParam4,
                ],
            ),
            (
                FxCC::GateEnabled,
                [
                    FxCC::GateParam1,
                    FxCC::GateParam2,
                    FxCC::GateParam3,
                    FxCC::GateParam4,
                ],
            ),
            (
                FxCC::WaveRectifierEnabled,
                [
                    FxCC::WaveRectifierParam1,
                    FxCC::WaveRectifierParam2,
                    FxCC::WaveRectifierParam3,
                    FxCC::WaveRectifierParam4,
                ],
            ),
            (
                FxCC::ChorusEnabled,
                [
                    FxCC::ChorusParam1,
                    FxCC::ChorusParam2,
                    FxCC::ChorusParam3,
                    FxCC::ChorusParam4,
                ],
            ),
            (
                FxCC::FlangerEnabled,
                [
                    FxCC::FlangerParam1,
                    FxCC::FlangerParam2,
                    FxCC::FlangerParam3,
                    FxCC::FlangerParam4,
                ],
            ),
            (
                FxCC::PhaserEnabled,
                [
                    FxCC::PhaserParam1,
                    FxCC::PhaserParam2,
                    FxCC::PhaserParam3,
                    FxCC::PhaserParam4,
                ],
            ),
            (
                FxCC::AutoPanEnabled,
                [
                    FxCC::AutoPanParam1,
                    FxCC::AutoPanParam2,
                    FxCC::AutoPanParam3,
                    FxCC::AutoPanParam4,
                ],
            ),
            (
                FxCC::TremoloEnabled,
                [
                    FxCC::TremoloParam1,
                    FxCC::TremoloParam2,
                    FxCC::TremoloParam3,
                    FxCC::TremoloParam4,
                ],
            ),
            (
                FxCC::DelayEnabled,
                [
                    FxCC::DelayParam1,
                    FxCC::DelayParam2,
                    FxCC::DelayParam3,
                    FxCC::DelayParam4,
                ],
            ),
            (
                FxCC::ReverbEnabled,
                [
                    FxCC::ReverbParam1,
                    FxCC::ReverbParam2,
                    FxCC::ReverbParam3,
                    FxCC::ReverbParam4,
                ],
            ),
            (
                FxCC::FilterEnabled,
                [
                    FxCC::FilterParam1,
                    FxCC::FilterParam2,
                    FxCC::FilterParam3,
                    FxCC::FilterParam4,
                ],
            ),
        ];

        for (effect_position, (enabled_ctor, param_ctors)) in blocks.iter().enumerate() {
            let base = u8::try_from(effect_position).unwrap() * 6 + 1;

            assert_eq!(
                get_supported_effects_cc_from_cc_number(base, 7),
                Some(enabled_ctor(7)),
                "CC {base} (effect {effect_position} enable)"
            );
            for (slot, param_ctor) in param_ctors.iter().enumerate() {
                let cc_number = base + 1 + u8::try_from(slot).unwrap();
                assert_eq!(
                    get_supported_effects_cc_from_cc_number(cc_number, 7),
                    Some(param_ctor(7)),
                    "CC {cc_number} (effect {effect_position} param {slot})"
                );
            }
            assert_eq!(
                get_supported_effects_cc_from_cc_number(base + 5, 7),
                None,
                "CC {} (effect {effect_position} block separator)",
                base + 5
            );
        }
    }

    #[test]
    fn get_supported_effects_cc_returns_none_outside_the_mapped_blocks() {
        assert_eq!(get_supported_effects_cc_from_cc_number(0, 0), None);
        for cc_number in 90u8..=200 {
            assert_eq!(
                get_supported_effects_cc_from_cc_number(cc_number, 0),
                None,
                "CC {cc_number} is past the last effect block"
            );
        }
    }

    #[test]
    fn get_supported_effects_cc_preserves_the_raw_value() {
        assert_eq!(
            get_supported_effects_cc_from_cc_number(44, 3),
            Some(FxCC::ChorusParam1(3))
        );
        assert_eq!(
            get_supported_effects_cc_from_cc_number(44, 126),
            Some(FxCC::ChorusParam1(126))
        );
    }
}
