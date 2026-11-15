use strum_macros::{Display, FromRepr};

/// MIDI events received from input devices and forwarded to the synthesizer.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum MidiEvent {
    /// Note on event (note number, velocity).
    NoteOn(u8, u8),
    /// Note off event.
    NoteOff,
    /// Input control change message.
    ControlChange(CC),
    /// Effects control change message,
    EffectsControlChange(FxCC),
    /// Pitch bend event (14-bit unsigned value, center at 8192).
    PitchBend(u16),
    /// Channel pressure (aftertouch) event (pressure value).
    ChannelPressure(u8),
    /// Midi Transport Stop Message
    Stop,
    /// Clock pulse event
    Clock,
    /// Reset event - Usually from a panic button
    Reset,
    /// Program change event (program number).
    ProgramChange(u8),
}

/// MIDI Control Change message types mapped to synthesizer parameters.
#[derive(Debug, PartialEq, Eq, Clone, Copy, Display)]
pub enum CC {
    /// Mod wheel position (CC 1).
    ModWheel(u8),
    /// Velocity curve adjustment.
    VelocityCurve(u8),
    /// Pitch bend range adjustment.
    PitchBendRange(u8),
    /// Master volume (CC 7).
    Volume(u8),
    /// Master mute toggle.
    Mute(u8),
    /// Master stereo balance.
    Balance(u8),
    /// Sub-oscillator waveform parameter 1.
    SubOscillatorShapeParameter1(u8),
    /// Sub-oscillator waveform parameter 2.
    SubOscillatorShapeParameter2(u8),
    /// Sub-Oscillator waveform parameter 3.
    SubOscillatorShapeParameter3(u8),
    /// Oscillator 1 waveform parameter 1.
    Oscillator1ShapeParameter1(u8),
    /// Oscillator 1 waveform parameter 2.
    Oscillator1ShapeParameter2(u8),
    /// Oscillator 1 waveform parameter 3.
    Oscillator1ShapeParameter3(u8),
    /// Oscillator 2 waveform parameter 1.
    Oscillator2ShapeParameter1(u8),
    /// Oscillator 2 waveform parameter 2.
    Oscillator2ShapeParameter2(u8),
    /// Oscillator 2 waveform parameter 3.
    Oscillator2ShapeParameter3(u8),
    /// Oscillator 3 waveform parameter 1.
    Oscillator3ShapeParameter1(u8),
    /// Oscillator 3 waveform parameter 2.
    Oscillator3ShapeParameter2(u8),
    /// Oscillator 3 waveform parameter 3.
    Oscillator3ShapeParameter3(u8),
    /// Toggle oscillator key sync.
    OscillatorKeySyncEnabled(u8),
    /// Sub-oscillator pitch envelope amount.
    SubOscillatorPitchEnvelopeAmount(u8),
    /// Oscillator 1 pitch envelope amount.
    Oscillator1PitchEnvelopeAmount(u8),
    /// Oscillator 2 pitch envelope amount.
    Oscillator2PitchEnvelopeAmount(u8),
    /// Oscillator 3 pitch envelope amount.
    Oscillator3PitchEnvelopeAmount(u8),
    /// Envelope 1 attack time
    Envelope1AttackTime(u8),
    /// Envelope 1 decay time
    Envelope1DecayTime(u8),
    /// Envelope 1 sustain level
    Envelope1SustainLevel(u8),
    /// Envelope 1 release time
    Envelope1ReleaseTime(u8),
    /// Envelope 1 inversion toggle
    Envelope1Inverted(u8),
    /// Envelope 2 attack time
    Envelope2AttackTime(u8),
    /// Envelope 2 decay time
    Envelope2DecayTime(u8),
    /// Envelope 2 sustain level
    Envelope2SustainLevel(u8),
    /// Envelope 2 release time
    Envelope2ReleaseTime(u8),
    /// Envelope 2 inversion toggle
    Envelope2Inverted(u8),
    /// Envelope 2 Legato toggle
    Envelope2Legato(u8),
    /// Envelope 1 Legato toggle
    Envelope1Legato(u8),
    /// Portamento glide time.
    PortamentoTime(u8),
    /// Toggle oscillator hard sync.
    OscillatorHardSync(u8),
    /// Sub-oscillator waveform shape selection.
    SubOscillatorShape(u8),
    /// Oscillator 1 waveform shape selection.
    Oscillator1Shape(u8),
    /// Oscillator 2 waveform shape selection.
    Oscillator2Shape(u8),
    /// Oscillator 3 waveform shape selection.
    Oscillator3Shape(u8),
    /// Sub-oscillator coarse tune.
    SubOscillatorCourseTune(u8),
    /// Oscillator 1 coarse tune.
    Oscillator1CourseTune(u8),
    /// Oscillator 2 coarse tune.
    Oscillator2CourseTune(u8),
    /// Oscillator 3 coarse tune.
    Oscillator3CourseTune(u8),
    /// Sub-oscillator fine tune.
    SubOscillatorFineTune(u8),
    /// Oscillator 1 fine tune.
    Oscillator1FineTune(u8),
    /// Oscillator 2 fine tune.
    Oscillator2FineTune(u8),
    /// Oscillator 3 fine tune.
    Oscillator3FineTune(u8),
    /// Sub-oscillator mixer level.
    SubOscillatorLevel(u8),
    /// Oscillator 1 mixer level.
    Oscillator1Level(u8),
    /// Oscillator 2 mixer level.
    Oscillator2Level(u8),
    /// Oscillator 3 mixer level.
    Oscillator3Level(u8),
    /// Sub-oscillator mute toggle.
    SubOscillatorMute(u8),
    /// Oscillator 1 mute toggle.
    Oscillator1Mute(u8),
    /// Oscillator 2 mute toggle.
    Oscillator2Mute(u8),
    /// Oscillator 3 mute toggle.
    Oscillator3Mute(u8),
    /// Sub-oscillator stereo balance.
    SubOscillatorBalance(u8),
    /// Oscillator 1 stereo balance.
    Oscillator1Balance(u8),
    /// Oscillator 2 stereo balance.
    Oscillator2Balance(u8),
    /// Oscillator 3 stereo balance.
    Oscillator3Balance(u8),
    /// Sustain pedal (CC 64).
    SustainPedal(u8),
    /// Toggle portamento on/off.
    PortamentoEnabled(u8),
    /// Sub-oscillator clipper boost amount.
    SubOscillatorClipBoost(u8),
    /// Oscillator 1 clipper boost amount.
    Oscillator1ClipBoost(u8),
    /// Oscillator 2 clipper boost amount.
    Oscillator2ClipBoost(u8),
    /// Oscillator 3 clipper boost amount.
    Oscillator3ClipBoost(u8),
    /// Filter pole count selection.
    FilterPoles(u8),
    /// Filter resonance amount.
    FilterResonance(u8),
    /// Filter cutoff frequency.
    FilterCutoff(u8),
    /// Amplitude envelope release time.
    AmpEnvelopeReleaseTime(u8),
    /// Amplitude envelope attack time.
    AmpEnvelopeAttackTime(u8),
    /// Vibrato Modulation Source
    VibratoModSource(u8),
    /// Filter Cutoff Modulation Source
    FilterCutoffModSource(u8),
    /// Oscillator Pitch Modulation Source
    OscPitchModSource(u8),
    /// Amplitude envelope attack time.
    AmpEnvelopeDecayTime(u8),
    /// Amplitude envelope sustain level.
    AmpEnvelopeSustainLevel(u8),
    /// Amplitude envelope inversion toggle.
    AmpEnvelopeInverted(u8),
    /// Osc Clipper Boost Modulation Source
    OscClipperBoostModSource(u8),
    /// Osc Shape Specific Modulation Source.
    OscShapeSpecificModSource(u8),
    /// Sample and Hold input Modulation Source
    SampleAndHoldInputModSource(u8),
    /// Sample and Hold clock Modulation Source
    SampleAndHoldClockModSource(u8),
    /// Filter envelope attack time.
    FilterEnvelopeAttackTime(u8),
    /// Filter envelope decay time.
    FilterEnvelopeDecayTime(u8),
    /// Filter envelope sustain level.
    FilterEnvelopeSustainLevel(u8),
    /// Filter envelope release time.
    FilterEnvelopeReleaseTime(u8),
    /// Filter envelope inversion toggle.
    FilterEnvelopeInverted(u8),
    /// Filter envelope modulation amount.
    FilterEnvelopeAmount(u8),
    /// Filter key tracking amount.
    KeyTrackingAmount(u8),
    /// Toggle LFO2 key sync.
    LFO2KeySync(u8),
    /// Toggle LFO2 clock sync.
    LFO2ClockSync(u8),
    ///  LFO2 frequency.
    LFO2Frequency(u8),
    ///  LFO2 center value.
    LFO2CenterValue(u8),
    ///  LFO2 range.
    LFO2Range(u8),
    ///  LFO2 waveform shape.
    LFO2WaveShape(u8),
    ///  LFO2 phase offset.
    LFO2Phase(u8),
    /// Reset mod wheel LFO2 phase to zero.
    LFO2Reset,
    /// Toggle Vibrato lfo clock sync.
    VibratoLFOClockSync(u8),
    /// Vibrato LFO frequency.
    VibratoLFOFrequency(u8),
    /// Vibrato LFO center value.
    VibratoLFOCenterValue(u8),
    /// Vibrato LFO range.
    VibratoLFORange(u8),
    /// Vibrato LFO waveform shape.
    VibratoLFOWaveShape(u8),
    /// Vibrato LFO phase offset.
    VibratoLFOPhase(u8),
    /// Reset mod wheel LFO phase to zero.
    VibratoLFOReset,
    /// Toggle Vibrato lfo key sync.
    VibratoLFOKeySync(u8),
    /// LFO1 frequency.
    LFO1Frequency(u8),
    /// LFO1 amount.
    FilterModAmount(u8),
    /// LFO1 waveform shape.
    LFO1WaveShape(u8),
    /// LFO1 phase offset.
    LFO1Phase(u8),
    /// Reset LFO 1 phase to zero.
    LFO1Reset,
    /// Toggle LFO1 clock sync.
    LFO1ClockSync(u8),
    /// Toggle LFO 1 key sync.
    LFO1KeySync(u8),
    ///  LFO1 range.
    LFO1Range(u8),
    ///  LFO1 center value.
    LFO1CenterValue(u8),
    /// Amp Envelope Legato toggle
    AmpEnvelopeLegato(u8),
    /// Filter Cutoff Envelope Legato toggle
    FilterEnvelopeLegato(u8),
    /// Turn off all currently sounding notes.
    AllNotesOff,
}

/// MIDI Control Change message types mapped to effects parameters.
#[derive(Debug, PartialEq, Eq, Clone, Copy, Display)]
pub enum FxCC {
    /// Enable/Disable the Saturation effect
    SaturationEnabled(u8),
    /// Saturation effect type
    SaturationParam1(u8),
    /// Saturation effect amount
    SaturationParam2(u8),
    /// Saturation effect gain cut
    SaturationParam3(u8),
    /// Saturation effect
    SaturationParam4(u8),
    /// Enable/Disable the Compressor effect
    CompressorEnabled(u8),
    /// Compressor effect threshold
    CompressorParam1(u8),
    /// Compressor effect ratio
    CompressorParam2(u8),
    /// Compressor effect makeup gain
    CompressorParam3(u8),
    /// Compressor effect dry/wet blend
    CompressorParam4(u8),
    /// Enable/Disable the Wave Folder effect
    WaveFolderEnabled(u8),
    /// Wave Folder effect fold amount
    WaveFolderParam1(u8),
    /// Wave Folder effect enable/disable independent negative fold
    WaveFolderParam2(u8),
    /// Wave Folder effect negative fold amount
    WaveFolderParam3(u8),
    /// Wave Folder effect saved for future use
    WaveFolderParam4(u8),
    /// Enable/Disable the Bit Crush effect
    BitCrusherEnabled(u8),
    /// Bit Crusher effect factor to reduce the sample rate by
    BitCrusherParam1(u8),
    /// Bit Crusher effect number of bits to reduce the bit rate to
    BitCrusherParam2(u8),
    /// Bit Crusher effect dry/wet blend
    BitCrusherParam3(u8),
    /// Bit Crusher effect saved for future use
    BitCrusherParam4(u8),
    /// Enable/Disable the Clipper effect
    ClipperEnabled(u8),
    /// Clipper effect threshold
    ClipperParam1(u8),
    /// Clipper effect pre-clip boost
    ClipperParam2(u8),
    /// Clipper effect post-clip makeup gain
    ClipperParam3(u8),
    /// Clipper effect notch mode enable/disable
    ClipperParam4(u8),
    /// Enable/Disable the Clipper Gate effect
    GateEnabled(u8),
    /// Gate Clipper effect threshold
    GateParam1(u8),
    /// Gate Clipper effect pre-gate gain cut
    GateParam2(u8),
    /// Gate Clipper effect pre-gate gain cut
    GateParam3(u8),
    /// Gate Clipper effect pre-gate gain cut
    GateParam4(u8),
    /// Enable/Disable the Rectifier effect
    WaveRectifierEnabled(u8),
    /// Wave Rectifier effects full wave mode enable/disable
    WaveRectifierParam1(u8),
    /// Wave Rectifier effects dry/wet blend
    WaveRectifierParam2(u8),
    /// Wave Rectifier effects saved for future use
    WaveRectifierParam3(u8),
    /// Wave Rectifier effects
    WaveRectifierParam4(u8),
    /// Enable/Disable the Chorus effect
    ChorusEnabled(u8),
    /// Chorus effect depth
    ChorusParam1(u8),
    /// Chorus effect rate
    ChorusParam2(u8),
    /// Chorus effect feedback
    ChorusParam3(u8),
    /// Chorus effect dry/wet blend
    ChorusParam4(u8),
    /// Enable/Disable the Flanger effect
    FlangerEnabled(u8),
    /// Flange effect depth
    FlangerParam1(u8),
    /// Flange effect rate
    FlangerParam2(u8),
    /// Flange effect feedback
    FlangerParam3(u8),
    /// Flange effect dry/wet blend
    FlangerParam4(u8),
    /// Enable/Disable the Phaser effect
    PhaserEnabled(u8),
    /// Phase effect rate
    PhaserParam1(u8),
    /// Phase effect dry/wet blend
    PhaserParam2(u8),
    /// Phaser effect saved for future use
    PhaserParam3(u8),
    /// Phaser effect saved for future use
    PhaserParam4(u8),
    /// Enable/Disable the Auto-Pan effect
    AutoPanEnabled(u8),
    /// Auto-Pam effect rate
    AutoPanParam1(u8),
    /// Auto-Pam effect width
    AutoPanParam2(u8),
    /// Auto-Pam effect wave shape
    AutoPanParam3(u8),
    /// Auto-Pan effect saved for future use
    AutoPanParam4(u8),
    /// Enable/Disable the Tremolo effect
    TremoloEnabled(u8),
    /// Tremolo effect rate
    TremoloParam1(u8),
    /// Tremolo effect depth
    TremoloParam2(u8),
    /// Tremolo effect wave shape
    TremoloParam3(u8),
    /// Tremolo effect saved for future use
    TremoloParam4(u8),
    /// Enable/Disable the Delay effect
    DelayEnabled(u8),
    /// Delay effect amount
    DelayParam1(u8),
    /// Delay effect time
    DelayParam2(u8),
    /// Delay effect feedback
    DelayParam3(u8),
    /// Delay effect phase delay enable/disable
    DelayParam4(u8),
    /// Enable/Disable the Reverb effect
    ReverbEnabled(u8),
    /// Reverb effect amount
    ReverbParam1(u8),
    /// Reverb effect size
    ReverbParam2(u8),
    /// Reverb effect length
    ReverbParam3(u8),
    /// Reverb effect saved for future use
    ReverbParam4(u8),
    /// Enable/Disable the Filter effect
    FilterEnabled(u8),
    /// Filter effect cutoff frequency
    FilterParam1(u8),
    /// Filter effect resonance
    FilterParam2(u8),
    /// Filter effect mode select
    FilterParam3(u8),
    /// Utility Filter effect saved for future use
    FilterParam4(u8),
}

/// MIDI device update events sent between UI and MIDI module.
///
/// Note: `MidiInputPort` is a midir-specific type. To avoid pulling midir into
/// the types crate, the port is represented as an opaque index + name pair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MidiDeviceUpdateEvents {
    /// Updated list of available MIDI input port names.
    InputPortList(Vec<String>),
    /// Request to connect to a MIDI input port by name.
    InputPortByName(String),
    /// A MIDI input port was selected (index and port name).
    InputPortSelected {
        /// Index of the selected port in the port list.
        index: usize,
        /// Name of the selected port.
        port_name: String,
    },
    /// The current MIDI input port was disconnected.
    InputPortCleared,
    /// User selected a MIDI input port from the UI.
    UIMidiInputPort(String),
    /// User changed the MIDI input channel filter from the UI.
    UIMidiInputChannelIndex(String),
}

/// MIDI channel filter index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, FromRepr)]
#[repr(i32)]
pub enum MidiChannelIndex {
    /// Receive on all MIDI channels.
    Omni = 0,
}
