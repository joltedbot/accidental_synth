/// Internal Clock and related function
pub mod clock;
mod constants;
mod event_listener;
mod midi_messages;
/// Functions for converting normalized MIDI values to synthesizer parameter ranges.
pub mod midi_value_converters;
mod patch_format;
mod patch_format_structs;
/// Patch and preset file management for saving and loading synthesizer state.
pub mod patches;
mod process_cc_values;
mod sample_generator;
mod set_parameters;

pub use self::set_parameters::set_module_parameters_from_preset;

use self::constants::MAX_MIDI_KEY_VELOCITY;

use accsyn_core::audio_events::OutputStreamParameters;
use accsyn_core::defaults::Defaults;
use accsyn_core::midi_events::MidiEvent;
use accsyn_core::synth_events::{
    EnvelopeIndex, LfoIndex, OscillatorIndex, SynthesizerUpdateEvents,
};
use accsyn_core::ui_events::UIUpdates;

use crate::modules::effects::EffectParameters;
use crate::modules::envelope::EnvelopeParameters;
use crate::modules::filter::FilterParameters;
use crate::modules::lfo::LfoParameters;
use crate::modules::mixer::MixerInput;
use crate::modules::oscillator::OscillatorParameters;
use crate::synthesizer::constants::{
    MIDI_CLOCK_OFF_BPM_VALUE, SYNTHESIZER_MESSAGE_SENDER_CAPACITY,
};
use crate::synthesizer::event_listener::start_update_event_listener;
use crate::synthesizer::midi_messages::{
    process_midi_channel_pressure_message, process_midi_note_off_message,
    process_midi_note_on_message, process_midi_pitch_bend_message,
    process_midi_program_change_message, process_midi_reset_message,
};
use crate::synthesizer::process_cc_values::{
    process_midi_effects_cc_values, process_midi_input_cc_values,
};
use crate::synthesizer::sample_generator::sample_generator;

use crate::modules::mod_matrix::ModMatrixParameters;
use crate::synthesizer::clock::{Clock, ClockParameters};
use crate::synthesizer::patches::Patches;
use accsyn_core::parameter_types::{Balance, NormalizedValue, VelocityCurve};
use anyhow::Result;
use crossbeam_channel::{Receiver, Sender};
use rtrb::Producer;
use serde::{Deserialize, Serialize};
use std::default::Default;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicU32};
use std::sync::{Arc, Mutex};
use std::thread;
use strum::EnumCount;

#[derive(Debug, Clone, Copy)]
enum MidiNoteEvent {
    NoteOn = 1,
    NoteOff = 2,
    Reset = 3,
}

#[derive(Default, Debug, Clone, Copy)]
enum MidiGateEvent {
    #[default]
    Wait = 0,
    GateOn = 1,
    GateOff = 2,
    Reset = 3,
}

#[derive(Debug)]
struct CurrentNote {
    midi_note: AtomicU8,
    velocity: AtomicU32,
}

impl Default for CurrentNote {
    fn default() -> Self {
        Self {
            midi_note: AtomicU8::new(0),
            velocity: AtomicU32::new(MAX_MIDI_KEY_VELOCITY.to_bits()),
        }
    }
}

/// Parameters controlled by the MIDI keyboard input.
#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct KeyboardParameters {
    mod_wheel_amount: NormalizedValue,
    aftertouch_amount: NormalizedValue,
    /// Exponent applied to incoming velocity values.
    pub velocity_curve: VelocityCurve,
    /// Whether the output signal polarity is inverted.
    pub polarity_flipped: AtomicBool,
    /// Maximum pitch bend range in semitones.
    pub pitch_bend_range: AtomicU8,
}

impl KeyboardParameters {
    /// Replace all the values in this `KeyboardParameters` with the values from the provided `KeyboardParameters`.
    pub fn assign_from(&self, parameters: &Self) {
        self.mod_wheel_amount
            .store(parameters.mod_wheel_amount.load());
        self.aftertouch_amount
            .store(parameters.aftertouch_amount.load());
        self.velocity_curve.store(parameters.velocity_curve.load());
        self.polarity_flipped
            .store(parameters.polarity_flipped.load(Relaxed), Relaxed);
        self.pitch_bend_range
            .store(parameters.pitch_bend_range.load(Relaxed), Relaxed);
    }
}

impl Default for KeyboardParameters {
    fn default() -> Self {
        Self {
            mod_wheel_amount: NormalizedValue::default(),
            aftertouch_amount: NormalizedValue::default(),
            velocity_curve: VelocityCurve::new(Defaults::LINEAR_VELOCITY_CURVE_EXPONENT),
            polarity_flipped: AtomicBool::new(false),
            pitch_bend_range: AtomicU8::new(Defaults::PITCH_BEND_RANGE),
        }
    }
}

/// Level, balance, and mute state for a single oscillator in the quad mixer.
#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct QuadMixerInput {
    /// Index id from the `OscillatorIndex` enum
    pub index: AtomicI32,
    /// Output level for this mixer input.
    pub level: NormalizedValue,
    /// Stereo balance position for this mixer input.
    pub balance: Balance,
    /// Whether this mixer input is muted.
    pub is_muted: AtomicBool,
}

impl QuadMixerInput {
    /// Replace all the values in this `QuadMixerInput` with the values from the provided `QuadMixerInput`.
    pub fn assign_from(&self, parameters: &Self) {
        self.index.store(parameters.index.load(Relaxed), Relaxed);
        self.level.store(parameters.level.load());
        self.balance.store(parameters.balance.load());
        self.is_muted
            .store(parameters.is_muted.load(Relaxed), Relaxed);
    }
}

impl Default for QuadMixerInput {
    fn default() -> Self {
        Self {
            index: AtomicI32::new(0),
            level: NormalizedValue::new(Defaults::QUAD_MIXER_LEVEL),
            balance: Balance::new(Defaults::QUAD_MIXER_BALANCE),
            is_muted: AtomicBool::new(false),
        }
    }
}

/// Parameters for the output mixer including per-oscillator sub-mixer inputs.
#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct MixerParameters {
    /// Master output level.
    pub level: NormalizedValue,
    /// Master stereo balance position.
    pub balance: Balance,
    /// Whether the master output is muted.
    pub is_muted: AtomicBool,
    /// The current state of the output soft clipping
    pub soft_clip_is_enabled: AtomicBool,
    /// Per-oscillator mixer input controls.
    pub quad_mixer_inputs: [QuadMixerInput; 4],
}

impl MixerParameters {
    /// Replace all the values in this `MixerParameters` with the values from the provided `MixerParameters`.
    pub fn assign_from(&self, parameters: &Self) {
        self.level.store(parameters.level.load());
        self.balance.store(parameters.balance.load());
        self.is_muted
            .store(parameters.is_muted.load(Relaxed), Relaxed);
        self.soft_clip_is_enabled
            .store(parameters.soft_clip_is_enabled.load(Relaxed), Relaxed);

        parameters
            .quad_mixer_inputs
            .iter()
            .enumerate()
            .for_each(|(index, input)| {
                self.quad_mixer_inputs[index].assign_from(input);
            });
    }
}

impl Default for MixerParameters {
    fn default() -> Self {
        Self {
            level: NormalizedValue::new(Defaults::OUTPUT_MIXER_LEVEL),
            balance: Balance::new(Defaults::OUTPUT_MIXER_BALANCE),
            is_muted: AtomicBool::new(Defaults::OUTPUT_MIXER_IS_MUTED),
            soft_clip_is_enabled: AtomicBool::new(Defaults::OUTPUT_SOFT_CLIP_ENABLED),
            quad_mixer_inputs: Default::default(),
        }
    }
}

/// Shared parameter state for all synthesizer modules, accessed atomically from multiple threads.
#[derive(Default, Debug, Serialize, Deserialize)]
pub struct ModuleParameters {
    /// Filter module parameters.
    #[serde(default)]
    pub filter: FilterParameters,
    /// Output mixer parameters including per-oscillator levels.
    #[serde(default)]
    pub mixer: MixerParameters,
    #[serde(default)]
    /// Keyboard-related parameters such as velocity curve and pitch bend range.
    pub keyboard: KeyboardParameters,
    /// Parameters for the two LFOs (mod wheel and filter).
    #[serde(default)]
    pub lfos: [LfoParameters; LfoIndex::COUNT],
    /// Parameters for the three envelopes (amplitude, pitch, and filter).
    #[serde(default)]
    pub envelopes: [EnvelopeParameters; EnvelopeIndex::COUNT],
    /// Parameters for each of the four oscillators.
    #[serde(default)]
    pub oscillators: [OscillatorParameters; OscillatorIndex::COUNT],
    /// Parameters for the audio effects chain.
    #[serde(default)]
    pub effects: Vec<EffectParameters>,
    /// Parameters for the modulation matrix.
    #[serde(default)]
    pub mod_matrix: ModMatrixParameters,
}

/// Top-level synthesizer coordinating MIDI input, DSP processing, and audio output.
pub struct Synthesizer {
    output_stream_parameters: OutputStreamParameters,
    current_note: Arc<CurrentNote>,
    /// Parameters for clock and clock synchronization
    clock_parameters: Arc<ClockParameters>,
    module_parameters: Arc<ModuleParameters>,
    ui_update_sender: Sender<SynthesizerUpdateEvents>,
    ui_update_receiver: Receiver<SynthesizerUpdateEvents>,
    patches: Arc<Mutex<Patches>>,
}

impl Synthesizer {
    /// Creates a new synthesizer with the given audio output stream parameters.
    ///
    /// # Errors
    ///
    /// Returns an error if it cannot create the initial synthesizer parameters from the `init` preset
    pub fn new(output_stream_parameters: OutputStreamParameters) -> Result<Self> {
        log::info!(target: "synthesizer", "Constructing Synthesizer Module");

        let (ui_update_sender, ui_update_receiver) =
            crossbeam_channel::bounded(SYNTHESIZER_MESSAGE_SENDER_CAPACITY);

        let module_parameters = patches::init_module_parameters()?;
        let patches = Patches::new()?;

        Ok(Self {
            output_stream_parameters,
            current_note: Arc::new(CurrentNote::default()),
            clock_parameters: Arc::new(ClockParameters::default()),
            module_parameters: Arc::new(module_parameters),
            ui_update_sender,
            ui_update_receiver,
            patches: Arc::new(Mutex::new(patches)),
        })
    }

    /// Returns a clone of the channel sender for dispatching synthesizer update events.
    #[must_use]
    pub fn get_ui_update_sender(&self) -> Sender<SynthesizerUpdateEvents> {
        self.ui_update_sender.clone()
    }

    /// Returns a shared reference to the synthesizer module parameters.
    #[must_use]
    pub fn get_module_parameters(&self) -> Arc<ModuleParameters> {
        self.module_parameters.clone()
    }

    /// Returns a shared reference to the synthesizer clock parameters.
    #[must_use]
    pub fn get_clock_parameters(&self) -> Arc<ClockParameters> {
        self.clock_parameters.clone()
    }

    /// Starts the synthesizer's MIDI listener, event handler, and sample generation threads.
    ///
    /// # Errors
    ///
    /// Returns an error if it cannot start the main synthesizer sample generation engine process
    pub fn run(
        &mut self,
        midi_message_receiver: Receiver<MidiEvent>,
        sample_buffer_receiver: Receiver<Producer<f32>>,
        ui_update_sender: Sender<UIUpdates>,
    ) -> Result<()> {
        log::debug!(target: "synthesizer", "Start the midi event listener thread");

        let synthesizer_update_sender = self.ui_update_sender.clone();

        self.start_internal_clock_listener(&synthesizer_update_sender.clone());

        self.start_midi_event_listener(
            midi_message_receiver,
            ui_update_sender.clone(),
            synthesizer_update_sender,
        );

        log::debug!(target: "synthesizer", "Start the update event listener thread");
        start_update_event_listener(
            self.ui_update_receiver.clone(),
            self.module_parameters.clone(),
            self.clock_parameters.clone(),
            self.patches.clone(),
            ui_update_sender,
        );

        log::debug!(target: "synthesizer", "Start the synthesizer thread");
        sample_generator(
            sample_buffer_receiver,
            self.output_stream_parameters.clone(),
            &self.current_note,
            &self.module_parameters,
        )?;

        Ok(())
    }

    fn start_internal_clock_listener(
        &self,
        synthesizer_update_sender: &Sender<SynthesizerUpdateEvents>,
    ) {
        let clock_parameters = self.clock_parameters.clone();
        let update_sender = synthesizer_update_sender.clone();
        let mut clock = Clock::new();
        let clock_update_receiver = clock.get_tick_receiver();
        clock.start_internal_clock(&clock_parameters);

        thread::spawn(move || {
            log::debug!(target: "synthesizer", "start_internal_clock_listener(): spawned thread to receive clock \
            events");

            while let Ok(_ticked) = clock_update_receiver.recv() {
                if clock_parameters.source_is_midi.load(Relaxed) {
                    continue;
                }

                if clock.tick_is_32nd_note() {
                    log::trace!(target: "synthesizer", "Internal Clock tick is 32nd note");
                    if let Err(e) =
                        update_sender.send(SynthesizerUpdateEvents::InternalThirtySecondNote)
                    {
                        log::error!(target: "synthesizer", "Failed to send internal clock tick 32nd note to \
                                synthesizer: {e}");
                    }
                }
            }
        });
    }

    fn start_midi_event_listener(
        &self,
        midi_message_receiver: Receiver<MidiEvent>,
        ui_update_sender: Sender<UIUpdates>,
        synthesizer_update_sender: Sender<SynthesizerUpdateEvents>,
    ) {
        let current_note = self.current_note.clone();
        let module_parameters = self.module_parameters.clone();
        let clock_parameters = self.clock_parameters.clone();
        let mut clock = Clock::new();

        thread::spawn(move || {
            log::debug!(target: "synthesizer", "start_midi_event_listener(): spawned thread to receive MIDI events");

            while let Ok(event) = midi_message_receiver.recv() {
                match event {
                    MidiEvent::NoteOn(midi_note, velocity) => {
                        log::trace!(target: "synthesizer::midievent", "Midi Note On: {midi_note} - velocity \
                        {velocity}");
                        process_midi_note_on_message(
                            &module_parameters,
                            &current_note,
                            midi_note,
                            velocity,
                            &ui_update_sender,
                        );
                    }
                    MidiEvent::NoteOff => {
                        log::trace!(target: "synthesizer::midievent", "Midi Note Off");
                        process_midi_note_off_message(&module_parameters);
                    }
                    MidiEvent::PitchBend(bend_amount) => {
                        log::trace!(target: "synthesizer::midievent", "Midi Pitch Bend ({bend_amount})");
                        process_midi_pitch_bend_message(
                            &module_parameters.oscillators,
                            module_parameters.keyboard.pitch_bend_range.load(Relaxed),
                            bend_amount,
                        );
                    }
                    MidiEvent::ChannelPressure(pressure_value) => {
                        log::trace!(target: "synthesizer::midievent", "Midi Channel Pressure ({pressure_value})");

                        process_midi_channel_pressure_message(
                            &module_parameters.keyboard,
                            pressure_value,
                        );
                    }
                    MidiEvent::ProgramChange(program_number) => {
                        log::trace!(target: "synthesizer::midievent", "Midi Program Change ({program_number})");
                        process_midi_program_change_message(
                            &ui_update_sender,
                            &synthesizer_update_sender,
                            program_number,
                        );
                    }
                    MidiEvent::Stop => {
                        log::trace!(target: "synthesizer::midievent", "Midi Transport Stop Event");

                        if !clock_parameters.source_is_midi.load(Relaxed) {
                            continue;
                        }

                        clock_parameters
                            .midi_bpm
                            .store(MIDI_CLOCK_OFF_BPM_VALUE, Relaxed);
                        if let Err(e) = ui_update_sender
                            .send(UIUpdates::ClockBPM(i32::from(MIDI_CLOCK_OFF_BPM_VALUE)))
                        {
                            log::error!(target: "synthesizer", "Failed to send midi transport stop update to the \
                                UI: {e}");
                        }
                    }
                    MidiEvent::Clock => {
                        if !clock_parameters.source_is_midi.load(Relaxed) {
                            continue;
                        }

                        if clock.tick_is_32nd_note() {
                            log::trace!(target: "synthesizer", "Midi Clock tick is 32nd note");
                            if let Err(e) = synthesizer_update_sender
                                .send(SynthesizerUpdateEvents::MidiThirtySecondNote)
                            {
                                log::error!(target: "synthesizer", "Failed to send midi clock tick 32nd note to \
                                synthesizer: {e}");
                            }
                        }
                    }
                    MidiEvent::ControlChange(value) => {
                        log::trace!(target: "synthesizer::midievent", "Midi CC ({value})");
                        process_midi_input_cc_values(value, &module_parameters, &ui_update_sender);
                    }
                    MidiEvent::EffectsControlChange(value) => {
                        log::trace!(target: "synthesizer::midievent", "Midi Effects CC ({value})");
                        process_midi_effects_cc_values(
                            value,
                            &module_parameters,
                            &ui_update_sender,
                        );
                    }
                    MidiEvent::Reset => {
                        log::trace!(target: "synthesizer::midievent", "Midi Transport Reset Event");
                        process_midi_reset_message(&module_parameters);

                        if !clock_parameters.source_is_midi.load(Relaxed) {
                            continue;
                        }

                        clock_parameters
                            .midi_bpm
                            .store(MIDI_CLOCK_OFF_BPM_VALUE, Relaxed);
                        if let Err(e) = ui_update_sender
                            .send(UIUpdates::ClockBPM(i32::from(MIDI_CLOCK_OFF_BPM_VALUE)))
                        {
                            log::error!(target: "synthesizer", "Failed to send midi transport stop update to the \
                                UI: {e}");
                        }
                    }
                }
            }

            log::debug!(target: "synthesizer", "run(): MIDI event receiver thread has exited");
        });
    }

    /// Returns a clone of the Arc<Mutex<Patches>> for this synthesizer.
    #[must_use]
    pub fn patches(&self) -> Arc<Mutex<Patches>> {
        self.patches.clone()
    }
}

fn create_quad_mixer_inputs(module_parameters: &Arc<ModuleParameters>) -> [MixerInput; 4] {
    let sub_oscillator_mixer_input = create_mixer_input_from_oscillator_parameters(
        &module_parameters.mixer,
        OscillatorIndex::Sub,
    );
    let oscillator1_mixer_input = create_mixer_input_from_oscillator_parameters(
        &module_parameters.mixer,
        OscillatorIndex::One,
    );
    let oscillator2_mixer_input = create_mixer_input_from_oscillator_parameters(
        &module_parameters.mixer,
        OscillatorIndex::Two,
    );
    let oscillator3_mixer_input = create_mixer_input_from_oscillator_parameters(
        &module_parameters.mixer,
        OscillatorIndex::Three,
    );
    [
        sub_oscillator_mixer_input,
        oscillator1_mixer_input,
        oscillator2_mixer_input,
        oscillator3_mixer_input,
    ]
}

fn create_mixer_input_from_oscillator_parameters(
    parameters: &MixerParameters,
    oscillator: OscillatorIndex,
) -> MixerInput {
    MixerInput {
        sample: 0.0,
        level: parameters.quad_mixer_inputs[oscillator as usize]
            .level
            .load(),
        balance: parameters.quad_mixer_inputs[oscillator as usize]
            .balance
            .load(),
        mute: parameters.quad_mixer_inputs[oscillator as usize]
            .is_muted
            .load(Relaxed),
    }
}
