/// Final gain stage with velocity sensitivity.
pub mod amplifier;
/// Schmidt Trigger Edge Detection
pub mod edge_detector;
/// Audio effects processing chain (wavefolder, clipper, delay, etc.).
pub mod effects;
/// ADSR envelope generators for amplitude and filter modulation.
pub mod envelope;
/// Resonant lowpass ladder filter with key tracking and envelope modulation.
pub mod filter;
/// Low-frequency oscillators for parameter modulation.
pub mod lfo;
/// Level and stereo balance mixing for oscillator and output stages.
pub mod mixer;
/// Modulation Matrix
pub mod mod_matrix;
/// Waveform generation oscillators supporting multiple wave shapes.
pub mod oscillator;
/// Highpass Output Filter module
pub mod output_filter;
/// All pass filter for use in various other effects
pub mod phase_shift_all_pass;
/// Sample and Hold modulation source
pub mod sample_and_hold;
