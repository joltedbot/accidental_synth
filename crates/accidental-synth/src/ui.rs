mod callbacks;
mod constants;
mod set_slint_values;
mod structs;
mod update_listener;

use super::{
    AccidentalSynth, AudioDevice, EffectsValues, EnvelopeValues, FilterCutoff, FilterOptions,
    GlobalOptions, LFOValues, MidiPort, Mixer, ModMatrixValues, Oscillator, PatchStatus,
};

use crate::ui::callbacks::register_callbacks;
use crate::ui::structs::{
    UIAudioDevice, UIClockOptions, UIEffect, UIEnvelope, UIFilterCutoff, UIFilterOptions, UILfo,
    UIMidiPort, UIMixer, UIModMatrix, UIOscillator,
};
use crate::ui::update_listener::start_ui_update_listener;
use accsyn_core::audio_events::AudioDeviceUpdateEvents;
use accsyn_core::defaults::Defaults;
use accsyn_core::math::{
    lfo_center_value_from_normal_value, lfo_range_value_from_normal_value,
    normal_value_from_exponential_level_curve, normalize_float_range,
};
use accsyn_core::parameter_types::NormalizedValue;
use accsyn_core::synth_events::{
    EnvelopeIndex, LfoIndex, OscillatorIndex, SynthesizerUpdateEvents,
};
use accsyn_core::ui_events::UIUpdates;
use accsyn_engine::modules::effects::EffectParameters;
use accsyn_engine::modules::oscillator::OscillatorParameters;
use accsyn_engine::synthesizer::clock::ClockParameters;
use accsyn_engine::synthesizer::midi_value_converters::{
    exponential_curve_lfo_frequency_from_normal_value,
    normal_value_from_filter_cutoff_exponential_curve,
};
use accsyn_engine::synthesizer::patches::{PatchList, Patches};
use accsyn_engine::synthesizer::{ModuleParameters, QuadMixerInput};
use accsyn_midi::MidiDeviceUpdateEvents;
use anyhow::Result;
use crossbeam_channel::{Receiver, Sender, bounded};
use slint::{ModelRc, SharedString, VecModel, Weak};
use std::rc::Rc;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::{Arc, Mutex, PoisonError};
use structs::UIGlobalOptions;
use strum::EnumCount;

const UI_UPDATE_CHANNEL_CAPACITY: usize = 10;

#[derive(Clone, Debug)]
pub(super) struct ParameterValues {
    audio_device: UIAudioDevice,
    midi_port: UIMidiPort,
    oscillators: Vec<UIOscillator>,
    oscillator_fine_tune: Vec<i32>,
    amp_envelope: UIEnvelope,
    filter_envelope: UIEnvelope,
    envelope1: UIEnvelope,
    envelope2: UIEnvelope,
    vibrato_lfo: UILfo,
    lfo1: UILfo,
    lfo2: UILfo,
    filter_cutoff: UIFilterCutoff,
    filter_options: UIFilterOptions,
    output_mixer: UIMixer,
    oscillator_mixer: Vec<UIMixer>,
    global_options: UIGlobalOptions,
    midi_screen: Vec<String>,
    mod_matrix: UIModMatrix,
    effects: Vec<UIEffect>,
    clock_options: UIClockOptions,
    selected_patch_index: Option<i32>,
}

pub struct UI {
    ui_update_sender: Sender<UIUpdates>,
    ui_update_receiver: Receiver<UIUpdates>,
    parameter_values: Arc<Mutex<ParameterValues>>,
}

impl UI {
    pub fn new(
        module_parameters: &Arc<ModuleParameters>,
        clock_parameters: &Arc<ClockParameters>,
    ) -> Self {
        log::info!(target: "ui", "Constructing UI Module");

        let (ui_update_sender, ui_update_receiver) = bounded(UI_UPDATE_CHANNEL_CAPACITY);

        let parameter_values = update_ui_values_from_module_parameters(
            UIAudioDevice::default(),
            UIMidiPort::default(),
            module_parameters,
            clock_parameters,
            None,
        );

        Self {
            ui_update_sender,
            ui_update_receiver,
            parameter_values: Arc::new(Mutex::new(parameter_values)),
        }
    }

    pub fn get_ui_update_sender(&self) -> Sender<UIUpdates> {
        self.ui_update_sender.clone()
    }

    pub fn run(
        &self,
        ui_weak: &Weak<AccidentalSynth>,
        midi_update_sender: &Sender<MidiDeviceUpdateEvents>,
        audio_output_device_sender: &Sender<AudioDeviceUpdateEvents>,
        synthesizer_update_sender: &Sender<SynthesizerUpdateEvents>,
        clock_parameters: &Arc<ClockParameters>,
        patches: Arc<Mutex<Patches>>,
    ) -> Result<()> {
        let ui_update_receiver = self.ui_update_receiver.clone();
        let unlocked_patches = patches.lock().unwrap_or_else(PoisonError::into_inner);
        let user_patch_directory = unlocked_patches.user_patch_directory();

        register_callbacks(
            &ui_weak.clone(),
            midi_update_sender,
            audio_output_device_sender,
            synthesizer_update_sender,
            &self.ui_update_sender.clone(),
            user_patch_directory,
        );

        let patch_list = unlocked_patches.patch_list();
        let user_patch_list = unlocked_patches.user_patch_names();
        drop(unlocked_patches);

        set_ui_default_values(
            ui_weak,
            &self.parameter_values,
            &patch_list,
            user_patch_list,
        )?;
        start_ui_update_listener(
            ui_update_receiver,
            ui_weak,
            &self.parameter_values,
            clock_parameters,
            patches,
        );

        Ok(())
    }
}
fn set_ui_default_values(
    ui_weak: &Weak<AccidentalSynth>,
    parameter_values: &Arc<Mutex<ParameterValues>>,
    patch_list: &PatchList,
    user_patch_list: Vec<String>,
) -> Result<()> {
    let values = parameter_values
        .lock()
        .unwrap_or_else(PoisonError::into_inner);

    push_values_to_ui(
        ui_weak,
        &values,
        Some(patch_list.all_names()),
        user_patch_list,
    )
}

pub(super) fn push_values_to_ui(
    ui_weak: &Weak<AccidentalSynth>,
    values: &ParameterValues,
    patch_list: Option<Vec<String>>,
    user_patch_list: Vec<String>,
) -> Result<()> {
    let ui_default_values = values.clone();

    ui_weak.upgrade_in_event_loop(move |ui| {
        ui.set_version(version());
        if let Some(patch_index) = ui_default_values.selected_patch_index {
            ui.set_selected_patch_index(patch_index);
        }
        ui.set_midi_port_values(slint_midi_port_from_ui_midi_port(
            &ui_default_values.midi_port,
        ));
        ui.set_audio_device_values(slint_audio_device_from_ui_audio_device(
            &ui_default_values.audio_device,
        ));
        if let Some(ref patch_list) = patch_list {
            ui.set_patch_list(slint_patches_list_from_ui_patches_list(patch_list));
        }

        ui.set_user_patch_list(slint_patches_list_from_ui_patches_list(&user_patch_list));
        ui.set_amp_envelope_values(slint_envelope_from_ui_envelope(
            &ui_default_values.amp_envelope,
        ));
        ui.set_filter_envelope_values(slint_envelope_from_ui_envelope(
            &ui_default_values.filter_envelope,
        ));
        ui.set_envelope1_values(slint_envelope_from_ui_envelope(
            &ui_default_values.envelope1,
        ));
        ui.set_effects_values(slint_effect_values_from_ui_effect_parameters(
            &ui_default_values.effects,
        ));
        ui.set_mod_matrix_values(slint_mod_matrix_values_from_ui_mod_matrix_parameters(
            &ui_default_values.mod_matrix,
        ));
        ui.set_vibrato_lfo_values(slint_lfo_from_ui_lfo(&ui_default_values.vibrato_lfo));
        ui.set_lfo1_values(slint_lfo_from_ui_lfo(&ui_default_values.lfo1));
        ui.set_lfo2_values(slint_lfo_from_ui_lfo(&ui_default_values.lfo2));
        ui.set_vibrato_frequency_display(exponential_curve_lfo_frequency_from_normal_value(
            ui_default_values.vibrato_lfo.frequency,
        ));
        ui.set_lfo1_frequency_display(exponential_curve_lfo_frequency_from_normal_value(
            ui_default_values.lfo1.frequency,
        ));
        ui.set_lfo2_frequency_display(exponential_curve_lfo_frequency_from_normal_value(
            ui_default_values.lfo2.frequency,
        ));
        ui.set_lfo1_center_value_display(lfo_center_value_from_normal_value(
            ui_default_values.lfo1.center_value,
        ));
        ui.set_lfo2_center_value_display(lfo_center_value_from_normal_value(
            ui_default_values.lfo2.center_value,
        ));
        ui.set_lfo1_range_display(lfo_range_value_from_normal_value(
            ui_default_values.lfo1.range,
        ));
        ui.set_lfo2_range_display(lfo_range_value_from_normal_value(
            ui_default_values.lfo2.range,
        ));

        ui.set_oscillator_values(slint_oscillators_from_oscillators(
            &ui_default_values.oscillators,
        ));
        ui.set_osc_fine_tune_cents(slint_oscillator_fine_tune_from_fine_tune_cents(
            ui_default_values.oscillator_fine_tune,
        ));
        ui.set_output_mixer_values(slint_mixer_from_ui_mixer_options(
            &ui_default_values.output_mixer,
        ));
        ui.set_oscillator_mixer_values(slint_oscillator_mixer_from_ui_oscillator_mixer(
            &ui_default_values.oscillator_mixer,
        ));
        ui.set_global_options_values(slint_global_options_from_ui_global_options(
            &ui_default_values.global_options,
        ));
        ui.set_filter_cutoff_values(slint_filter_cutoff_from_ui_filter_cutoff(
            ui_default_values.filter_cutoff,
        ));
        ui.set_filter_options_values(slint_filter_options_from_ui_filter_options(
            &ui_default_values.filter_options,
        ));
        ui.set_patch_generation(ui.get_patch_generation().wrapping_add(1));
        ui.set_midi_clock_value(ui_default_values.clock_options.midi_bpm);
        ui.set_internal_clock_bpm(ui_default_values.clock_options.internal_bpm);
    })?;

    Ok(())
}

pub(super) fn update_ui_values_from_module_parameters(
    audio_device: UIAudioDevice,
    midi_port: UIMidiPort,
    parameters: &Arc<ModuleParameters>,
    clock_parameters: &ClockParameters,
    selected_patch_index: Option<i32>,
) -> ParameterValues {
    ParameterValues {
        audio_device,
        midi_port,
        selected_patch_index,
        oscillators: oscillator_values_to_ui_oscillator_values(&parameters.oscillators),
        oscillator_fine_tune: oscillator_fine_tune_to_ui_oscillator_fine_tune(
            &parameters.oscillators,
        ),
        amp_envelope: UIEnvelope::from_synth_parameters(
            &parameters.envelopes[EnvelopeIndex::Amp as usize],
        ),
        filter_envelope: UIEnvelope::from_synth_parameters(
            &parameters.envelopes[EnvelopeIndex::Filter as usize],
        ),
        envelope1: UIEnvelope::from_synth_parameters(
            &parameters.envelopes[EnvelopeIndex::Envelope1 as usize],
        ),
        envelope2: UIEnvelope::from_synth_parameters(
            &parameters.envelopes[EnvelopeIndex::Envelope2 as usize],
        ),
        vibrato_lfo: UILfo::from_synth_parameters(&parameters.lfos[LfoIndex::Vibrato as usize]),
        lfo1: UILfo::from_synth_parameters(&parameters.lfos[LfoIndex::Lfo1 as usize]),
        lfo2: UILfo::from_synth_parameters(&parameters.lfos[LfoIndex::Lfo2 as usize]),
        filter_cutoff: UIFilterCutoff::from_synth_parameters(&parameters.filter),
        filter_options: UIFilterOptions::from_synth_parameters(
            &parameters.filter,
            &parameters.envelopes[EnvelopeIndex::Filter as usize],
        ),
        output_mixer: UIMixer::from_synth_parameters(&parameters.mixer),
        oscillator_mixer: oscillator_mixer_to_ui_oscillator_mixer(
            &parameters.mixer.quad_mixer_inputs,
        ),
        global_options: UIGlobalOptions::from_synth_parameters(
            &parameters.keyboard,
            &parameters.oscillators[0],
            &parameters.envelopes[EnvelopeIndex::Amp as usize],
            &parameters.mixer,
        ),
        midi_screen: Vec::new(),
        mod_matrix: UIModMatrix::from_synth_parameters(&parameters.mod_matrix),
        effects: synthesizer_effects_to_ui_effects(&parameters.effects),
        clock_options: UIClockOptions::from_clock_parameters(clock_parameters),
    }
}

fn oscillator_values_to_ui_oscillator_values(
    oscillators: &[OscillatorParameters],
) -> Vec<UIOscillator> {
    let mut ui_oscillators: Vec<UIOscillator> = Vec::with_capacity(OscillatorIndex::COUNT);
    for oscillator in oscillators {
        ui_oscillators.push(UIOscillator::from_synth_parameters(oscillator));
    }

    ui_oscillators
}

fn oscillator_fine_tune_to_ui_oscillator_fine_tune(
    oscillators: &[OscillatorParameters],
) -> Vec<i32> {
    oscillators
        .iter()
        .map(|osc| i32::from(osc.fine_tune.load()))
        .collect()
}

fn synthesizer_effects_to_ui_effects(effects: &[EffectParameters]) -> Vec<UIEffect> {
    let mut ui_effects: Vec<UIEffect> = Vec::new();
    for effect in effects {
        ui_effects.push(UIEffect {
            is_enabled: effect.is_enabled.load(Relaxed),
            parameters: effect
                .parameters
                .iter()
                .map(NormalizedValue::load)
                .collect::<Vec<f32>>(),
        });
    }

    ui_effects
}

fn oscillator_mixer_to_ui_oscillator_mixer(quad_mixer: &[QuadMixerInput]) -> Vec<UIMixer> {
    let mut ui_quad_mixer_values: Vec<UIMixer> = Vec::new();
    for strip in quad_mixer {
        ui_quad_mixer_values.push(UIMixer {
            level: normal_value_from_exponential_level_curve(strip.level.load()),
            balance: normalize_float_range(
                strip.balance.load(),
                Defaults::MIN_BALANCE_RANGE,
                Defaults::MAX_BALANCE_RANGE,
            ),
            is_muted: strip.is_muted.load(Relaxed),
        });
    }
    ui_quad_mixer_values
}

fn slint_oscillators_from_oscillators(oscillator_values: &[UIOscillator]) -> ModelRc<Oscillator> {
    let oscillators: VecModel<Oscillator> = oscillator_values
        .iter()
        .map(|osc| Oscillator {
            wave_shape_index: osc.wave_shape_index,
            fine_tune: osc.fine_tune,
            course_tune: osc.course_tune,
            clipper_boost: osc.clipper_boost,
            parameter1: osc.parameter1,
            parameter2: osc.parameter2,
            parameter3: osc.parameter3,
            pitch_envelope_amount: osc.pitch_envelope_amount,
        })
        .collect();

    ModelRc::from(Rc::new(oscillators))
}

fn slint_oscillator_fine_tune_from_fine_tune_cents(fine_tune_values: Vec<i32>) -> ModelRc<i32> {
    let oscillator_fine_tune_cents: VecModel<i32> = VecModel::from(fine_tune_values);
    ModelRc::from(Rc::new(oscillator_fine_tune_cents))
}

fn slint_audio_device_from_ui_audio_device(audio_device_values: &UIAudioDevice) -> AudioDevice {
    AudioDevice {
        output_device_index: audio_device_values.output_device_index,
        left_channel_index: audio_device_values.left_channel_index,
        right_channel_index: audio_device_values.right_channel_index,
        sample_rate_index: audio_device_values.sample_rate_index,
        buffer_size_index: audio_device_values.buffer_size_index,
        output_devices: vec_to_model_rc_shared_string(&audio_device_values.output_devices),
        left_channels: vec_to_model_rc_shared_string(&audio_device_values.left_channels),
        right_channels: vec_to_model_rc_shared_string(&audio_device_values.right_channels),
        sample_rates: vec_to_model_rc_shared_string(&audio_device_values.sample_rates),
        buffer_sizes: vec_to_model_rc_shared_string(&audio_device_values.buffer_sizes),
    }
}

fn slint_patches_save_status_from_ui_patch_save_status(
    save_status: &(bool, String),
) -> PatchStatus {
    PatchStatus {
        status: save_status.0,
        message: SharedString::from(save_status.1.clone()),
    }
}
fn slint_patches_list_from_ui_patches_list(patches_list: &[String]) -> ModelRc<SharedString> {
    let slint_presets = patches_list
        .iter()
        .map(SharedString::from)
        .collect::<Vec<SharedString>>();
    ModelRc::from(Rc::new(VecModel::from(slint_presets)))
}

fn slint_envelope_from_ui_envelope(envelope_values: &UIEnvelope) -> EnvelopeValues {
    EnvelopeValues {
        attack: envelope_values.attack,
        decay: envelope_values.decay,
        sustain: envelope_values.sustain,
        release: envelope_values.release,
        inverted: envelope_values.inverted,
        legato: envelope_values.legato,
    }
}
fn slint_lfo_from_ui_lfo(lfo_values: &UILfo) -> LFOValues {
    LFOValues {
        frequency: lfo_values.frequency,
        thirty_second_notes: SharedString::from(lfo_values.thirty_second_notes.clone()),
        clock_synced: lfo_values.clock_synced,
        key_synced: lfo_values.key_synced,
        phase: lfo_values.phase,
        wave_shape_index: lfo_values.wave_shape_index,
        center_value: lfo_values.center_value,
        range: lfo_values.range,
    }
}

fn slint_midi_port_from_ui_midi_port(midi_port_values: &UIMidiPort) -> MidiPort {
    MidiPort {
        input_ports: vec_to_model_rc_shared_string(&midi_port_values.input_ports),
        channels: vec_to_model_rc_shared_string(&midi_port_values.channels),
        effects_channels: vec_to_model_rc_shared_string(&midi_port_values.effects_channels),
        input_port_index: midi_port_values.input_port_index,
        input_channel_index: midi_port_values.input_channel_index,
        effects_channel_index: midi_port_values.effects_channel_index,
    }
}

fn slint_filter_cutoff_from_ui_filter_cutoff(filter_cutoff_values: UIFilterCutoff) -> FilterCutoff {
    FilterCutoff {
        cutoff: normal_value_from_filter_cutoff_exponential_curve(filter_cutoff_values.cutoff),
        resonance: filter_cutoff_values.resonance,
    }
}

fn slint_filter_options_from_ui_filter_options(
    filter_option_values: &UIFilterOptions,
) -> FilterOptions {
    FilterOptions {
        poles: filter_option_values.poles,
        key_track: filter_option_values.key_track,
        envelope_amount: filter_option_values.envelope_amount,
        cutoff_modulation_amount: filter_option_values.cutoff_modulation_amount,
        resonance_modulation_amount: filter_option_values.resonance_modulation_amount,
    }
}

fn slint_mixer_from_ui_mixer_options(mixer_values: &UIMixer) -> Mixer {
    Mixer {
        balance: mixer_values.balance,
        level: mixer_values.level,
        is_muted: mixer_values.is_muted,
    }
}

fn slint_oscillator_mixer_from_ui_oscillator_mixer(mixer_values: &[UIMixer]) -> ModelRc<Mixer> {
    let mixers: VecModel<Mixer> = mixer_values
        .iter()
        .map(|mixer| Mixer {
            balance: mixer.balance,
            level: mixer.level,
            is_muted: mixer.is_muted,
        })
        .collect();
    ModelRc::from(Rc::new(mixers))
}

fn slint_global_options_from_ui_global_options(
    global_option_values: &UIGlobalOptions,
) -> GlobalOptions {
    GlobalOptions {
        portamento_time: global_option_values.portamento_time,
        portamento_is_enabled: global_option_values.portamento_is_enabled,
        pitch_bend_range: global_option_values.pitch_bend_range,
        velocity_curve_slope: global_option_values.velocity_curve_slope,
        hard_sync_is_enabled: global_option_values.hard_sync_is_enabled,
        key_sync_is_enabled: global_option_values.key_sync_is_enabled,
        polarity_is_flipped: global_option_values.polarity_is_flipped,
        soft_clip_is_enabled: global_option_values.soft_clip_is_enabled,
        sustain_is_enabled: global_option_values.sustain_is_enabled,
    }
}

fn slint_mod_matrix_values_from_ui_mod_matrix_parameters(
    mod_matrix_values: &UIModMatrix,
) -> ModMatrixValues {
    ModMatrixValues {
        vibrato_source_index: mod_matrix_values.vibrato_amount_source_index,
        filter_cutoff_source_index: mod_matrix_values.filter_cutoff_source_index,
        osc_pitch_mod_source_index: mod_matrix_values.osc_pitch_mod_source_index,
        osc_clipper_boost_source_index: mod_matrix_values.osc_clipper_boost_source_index,
        osc_pwm_source_index: mod_matrix_values.osc_shape_specific_source_index,
        sample_and_hold_input_source_index: mod_matrix_values.sample_and_hold_input_source_index,
        sample_and_hold_clock_source_index: mod_matrix_values.sample_and_hold_clock_source_index,
        sample_and_hold_speed: mod_matrix_values.sample_and_hold_speed,
        oscillator_sub_index: mod_matrix_values.oscillator_sub_index,
        oscillator_one_index: mod_matrix_values.oscillator_one_index,
        oscillator_two_index: mod_matrix_values.oscillator_two_index,
        oscillator_three_index: mod_matrix_values.oscillator_three_index,
        portamento_time_index: mod_matrix_values.portamento_time_index,
        filter_resonance_source_index: mod_matrix_values.filter_resonance_source_index,
    }
}

fn slint_effect_values_from_ui_effect_parameters(
    input_values: &[UIEffect],
) -> ModelRc<EffectsValues> {
    ModelRc::new(VecModel::from(
        input_values
            .iter()
            .map(|effect| EffectsValues {
                is_enabled: effect.is_enabled,
                parameters: ModelRc::new(VecModel::from(effect.parameters.clone())),
            })
            .collect::<Vec<EffectsValues>>(),
    ))
}

fn vec_to_model_rc_shared_string(input_values: &[String]) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(
        input_values
            .iter()
            .map(SharedString::from)
            .collect::<Vec<SharedString>>(),
    ))
}

fn vec_to_model_rc_int(input_values: &Vec<i32>) -> ModelRc<i32> {
    ModelRc::new(VecModel::from(input_values.to_owned()))
}

fn version() -> SharedString {
    SharedString::from(env!("APP_VERSION"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossbeam_channel::internal::SelectHandle;

    #[test]
    fn new_returns_correct_object_contents() {
        let synth_parameters = Arc::new(ModuleParameters::default());
        let clock_parameters = Arc::new(ClockParameters::default());
        let ui = UI::new(&synth_parameters, &clock_parameters);
        let ui_update_sender = ui.get_ui_update_sender();
        assert!(ui_update_sender.is_ready());
    }
}
