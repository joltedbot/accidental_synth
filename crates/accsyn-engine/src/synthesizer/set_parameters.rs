use crate::modules::effects::{EffectIndex, EffectParameters};
use crate::modules::envelope::{
    EnvelopeParameters, MAX_ATTACK_MILLISECONDS, MAX_DECAY_MILLISECONDS, MAX_RELEASE_MILLISECONDS,
    MIN_ATTACK_MILLISECONDS, MIN_DECAY_MILLISECONDS, MIN_RELEASE_MILLISECONDS,
};
use crate::modules::filter::FilterParameters;
use crate::modules::lfo::LfoParameters;
use crate::modules::mod_matrix::Destination;
use crate::modules::oscillator::OscillatorParameters;
use crate::modules::oscillator::constants::{MAX_CLIP_BOOST, MIN_CLIP_BOOST};
use crate::synthesizer::constants::{MAX_PITCH_BEND_RANGE, MIN_PITCH_BEND_RANGE};
use crate::synthesizer::midi_value_converters::{
    exponential_curve_filter_cutoff_from_normal_value,
    exponential_curve_lfo_frequency_from_normal_value, normal_value_to_bool,
    normal_value_to_f32_range, normal_value_to_number_of_filter_poles,
    normal_value_to_signed_integer_range, normal_value_to_unsigned_integer_range,
    normal_value_to_wave_shape_index, velocity_curve_from_normal_value,
};
use crate::synthesizer::{KeyboardParameters, MixerParameters, ModuleParameters};
use accsyn_core::casting::{f32_to_u16_clamped, i32_to_i8_clamped, u32_to_u8_clamped};
use accsyn_core::defaults::Defaults;
use accsyn_core::math::{
    EXPONENTIAL_ENVELOPE_CURVE_ATTACK_VALUES, EXPONENTIAL_ENVELOPE_CURVE_DECAY_VALUES,
    EXPONENTIAL_ENVELOPE_CURVE_RELEASE_VALUES, EXPONENTIAL_PORTAMENTO_COEFFICIENT,
    exponential_curve_envelope_time_from_normal_value,
    exponential_curve_from_normal_value_and_coefficient,
    exponential_curve_level_adjustment_from_normal_value,
};
use accsyn_core::synth_events::OscillatorIndex;
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;

pub fn set_lfo_clock_sync(parameters: &LfoParameters, is_enabled: bool) {
    parameters.clock_synced.store(is_enabled, Relaxed);
}

pub fn set_lfo_key_sync(parameters: &LfoParameters, is_enabled: bool) {
    parameters.key_synced.store(is_enabled, Relaxed);
}

pub fn set_lfo_frequency(parameters: &LfoParameters, normal_value: f32) -> f32 {
    let frequency = exponential_curve_lfo_frequency_from_normal_value(normal_value);
    parameters.frequency.store(frequency);
    frequency
}

pub fn set_lfo_center_value(parameters: &LfoParameters, normal_value: f32) -> f32 {
    let center_value = normal_value_to_f32_range(
        normal_value,
        Defaults::MIN_LFO_CENTER_VALUE,
        Defaults::MAX_LFO_CENTER_VALUE,
    );
    parameters.center_value.store(center_value);
    center_value
}

pub fn set_lfo_range(parameters: &LfoParameters, normal_value: f32) -> f32 {
    let range = normal_value * Defaults::LFO_MAX_RANGE;
    parameters.range.store(range);
    range
}

pub fn set_lfo_phase(parameters: &LfoParameters, normal_value: f32) {
    parameters.phase.store(normal_value);
}

pub fn set_lfo_wave_shape(parameters: &LfoParameters, normal_value: f32) {
    let wave_shape_index = normal_value_to_wave_shape_index(normal_value);
    parameters.wave_shape.store(wave_shape_index, Relaxed);
}

pub fn set_lfo_phase_reset(parameters: &LfoParameters) {
    parameters.phase.store(Defaults::LFO_PHASE);
    parameters.reset.store(true, Relaxed);
}

pub fn set_key_tracking_amount(filter_parameters: &FilterParameters, normal_value: f32) {
    filter_parameters.key_tracking_amount.store(normal_value);
}

pub fn set_filter_mod_amount(filter_parameters: &FilterParameters, normal_value: f32) {
    filter_parameters
        .cutoff_modulation_amount
        .store(normal_value);
}

pub fn set_envelope_amount(envelope_parameters: &EnvelopeParameters, normal_value: f32) {
    envelope_parameters.amount.store(normal_value);
}

pub fn set_envelope_release_time(envelope_parameters: &EnvelopeParameters, normal_value: f32) {
    let milliseconds = exponential_curve_envelope_time_from_normal_value(
        normal_value,
        EXPONENTIAL_ENVELOPE_CURVE_RELEASE_VALUES,
        MIN_RELEASE_MILLISECONDS,
        MAX_RELEASE_MILLISECONDS,
    );
    envelope_parameters.release_ms.store(milliseconds);
}

pub fn set_envelope_sustain_level(envelope_parameters: &EnvelopeParameters, normal_value: f32) {
    envelope_parameters.sustain_level.store(normal_value);
}

pub fn set_envelope_sustain_pedal(envelope_parameters: &[EnvelopeParameters], normal_value: f32) {
    for envelope in envelope_parameters {
        envelope
            .sustain_pedal
            .store(normal_value_to_bool(normal_value), Relaxed);
    }
}

pub fn set_envelope_decay_time(envelope_parameters: &EnvelopeParameters, normal_value: f32) {
    let milliseconds = exponential_curve_envelope_time_from_normal_value(
        normal_value,
        EXPONENTIAL_ENVELOPE_CURVE_DECAY_VALUES,
        MIN_DECAY_MILLISECONDS,
        MAX_DECAY_MILLISECONDS,
    );
    envelope_parameters.decay_ms.store(milliseconds);
}

pub fn set_envelope_attack_time(envelope_parameters: &EnvelopeParameters, normal_value: f32) {
    let milliseconds = exponential_curve_envelope_time_from_normal_value(
        normal_value,
        EXPONENTIAL_ENVELOPE_CURVE_ATTACK_VALUES,
        MIN_ATTACK_MILLISECONDS,
        MAX_ATTACK_MILLISECONDS,
    );
    envelope_parameters.attack_ms.store(milliseconds);
}

pub fn set_envelope_inverted(envelope_parameters: &EnvelopeParameters, normal_value: f32) {
    let is_inverted = normal_value_to_bool(normal_value);
    envelope_parameters.is_inverted.store(is_inverted, Relaxed);
}

pub fn set_envelope_legato(envelope_parameters: &EnvelopeParameters, normal_value: f32) {
    let is_legato = normal_value_to_bool(normal_value);
    envelope_parameters
        .legato_is_enabled
        .store(is_legato, Relaxed);
}

pub fn set_filter_resonance(filter_parameters: &FilterParameters, normal_value: f32) {
    let resonance = normal_value_to_f32_range(
        normal_value,
        Defaults::MIN_FILTER_RESONANCE,
        Defaults::MAX_FILTER_RESONANCE,
    );

    filter_parameters.resonance.store(resonance);
}

pub fn set_filter_poles(filter_parameters: &FilterParameters, normal_value: f32) {
    let filter_poles = normal_value_to_number_of_filter_poles(normal_value);
    filter_parameters.filter_poles.store(filter_poles);
}

pub fn set_filter_cutoff(filter_parameters: &FilterParameters, normal_value: f32) {
    let cutoff_frequency = exponential_curve_filter_cutoff_from_normal_value(normal_value);
    filter_parameters.cutoff_frequency.store(cutoff_frequency);
}

pub fn set_output_balance(parameters: &MixerParameters, normal_value: f32) {
    let output_balance = normal_value_to_f32_range(normal_value, -1.0, 1.0);
    parameters.balance.store(output_balance);
}

pub fn set_output_level(parameters: &MixerParameters, normal_value: f32) {
    let output_level = exponential_curve_level_adjustment_from_normal_value(normal_value);
    parameters.level.store(output_level);
}

pub fn set_output_mute(parameters: &MixerParameters, normal_value: f32) {
    let is_muted = normal_value_to_bool(normal_value);
    parameters.is_muted.store(is_muted, Relaxed);
}

pub fn set_velocity_curve(parameters: &KeyboardParameters, normal_value: f32) {
    let velocity_curve = velocity_curve_from_normal_value(normal_value);
    parameters.velocity_curve.store(velocity_curve);
}

pub fn set_pitch_bend_range(parameters: &KeyboardParameters, normal_value: f32) {
    // Bounded to [MIN_PITCH_BEND_RANGE, MAX_PITCH_BEND_RANGE] (2–12), safely within u8 range
    let range = u32_to_u8_clamped(normal_value_to_unsigned_integer_range(
        normal_value,
        u32::from(MIN_PITCH_BEND_RANGE),
        u32::from(MAX_PITCH_BEND_RANGE),
    ));
    parameters.pitch_bend_range.store(range, Relaxed);
}

pub fn set_mod_wheel(parameters: &KeyboardParameters, normal_value: f32) {
    parameters.mod_wheel_amount.store(normal_value);
}

pub fn set_oscillator_shape_parameter1(parameters: &OscillatorParameters, normal_value: f32) {
    parameters.shape_parameter1.store(normal_value);
}

pub fn set_oscillator_shape_parameter2(parameters: &OscillatorParameters, normal_value: f32) {
    parameters.shape_parameter2.store(normal_value);
}

pub fn set_oscillator_polarity(parameters: &KeyboardParameters, is_flipped: bool) {
    parameters.polarity_flipped.store(is_flipped, Relaxed);
}

pub fn set_oscillator_soft_clip(parameters: &MixerParameters, is_enabled: bool) {
    parameters.soft_clip_is_enabled.store(is_enabled, Relaxed);
}

pub fn set_oscillator_key_sync(parameters: &[OscillatorParameters; 4], is_enabled: bool) {
    for parameters in parameters {
        parameters.key_sync_enabled.store(is_enabled, Relaxed);
    }
}

pub fn set_oscillator_hard_sync(parameters: &[OscillatorParameters; 4], is_enabled: bool) {
    for parameters in parameters {
        parameters.hard_sync_enabled.store(is_enabled, Relaxed);
    }
}

pub fn set_portamento_time(parameters: &[OscillatorParameters; 4], normal_value: f32) {
    // Exponential curve with coefficient 6.214_608 maps [0.0, 1.0] → [1, ~499] ms; safely within u16 range
    let speed = f32_to_u16_clamped(
        exponential_curve_from_normal_value_and_coefficient(
            normal_value,
            EXPONENTIAL_PORTAMENTO_COEFFICIENT,
        )
        .round(),
    );

    for parameters in parameters {
        parameters.portamento_time.store(speed);
    }
}

pub fn set_oscillator_clip_boost(parameters: &OscillatorParameters, normal_value: f32) {
    // The output value will be in the range of [MIN_CLIP_BOOST, MAX_CLIP_BOOST], safely within u8 range
    let boost = u32_to_u8_clamped(normal_value_to_unsigned_integer_range(
        normal_value,
        u32::from(MIN_CLIP_BOOST),
        u32::from(MAX_CLIP_BOOST),
    ));
    parameters.clipper_boost.store(boost, Relaxed);
}

pub fn set_oscillator_pitch_envelope_amount(
    parameters: &OscillatorParameters,
    normal_value: f32,
) -> f32 {
    let amount = normal_value_to_f32_range(
        normal_value,
        Defaults::OSCILLATOR_MIN_PITCH_ENVELOPE_AMOUNT,
        Defaults::OSCILLATOR_MAX_PITCH_ENVELOPE_AMOUNT,
    );

    parameters.pitch_envelope_amount.store(amount);
    amount
}

pub fn set_portamento_enabled(parameters: &[OscillatorParameters; 4], normal_value: f32) {
    for parameters in parameters {
        parameters
            .portamento_enabled
            .store(normal_value_to_bool(normal_value), Relaxed);
    }
}

pub fn set_oscillator_balance(
    parameters: &MixerParameters,
    oscillator: OscillatorIndex,
    normal_value: f32,
) {
    let balance = normal_value_to_f32_range(normal_value, -1.0, 1.0);
    parameters.quad_mixer_inputs[oscillator as usize]
        .balance
        .store(balance);
}

pub fn set_oscillator_mute(
    parameters: &MixerParameters,
    oscillator: OscillatorIndex,
    normal_value: f32,
) {
    let mute = normal_value_to_bool(normal_value);
    parameters.quad_mixer_inputs[oscillator as usize]
        .is_muted
        .swap(mute, Relaxed);
}

pub fn set_oscillator_level(
    parameters: &MixerParameters,
    oscillator: OscillatorIndex,
    normal_value: f32,
) {
    let level = exponential_curve_level_adjustment_from_normal_value(normal_value);
    parameters.quad_mixer_inputs[oscillator as usize]
        .level
        .store(level);
}

pub fn set_oscillator_fine_tune(parameters: &OscillatorParameters, normal_value: f32) -> i8 {
    // Bounded to [OSCILLATOR_FINE_TUNE_MIN_CENTS, OSCILLATOR_FINE_TUNE_MAX_CENTS] (-63..=63), within i8 range
    let cents = i32_to_i8_clamped(normal_value_to_signed_integer_range(
        normal_value,
        i32::from(Defaults::OSCILLATOR_FINE_TUNE_MIN_CENTS),
        i32::from(Defaults::OSCILLATOR_FINE_TUNE_MAX_CENTS),
    ));

    parameters.fine_tune.store(cents);
    cents
}

pub fn set_oscillator_course_tune(parameters: &OscillatorParameters, normal_value: f32) -> i8 {
    // Bounded to [OSCILLATOR_COURSE_TUNE_MIN_INTERVAL, OSCILLATOR_COURSE_TUNE_MAX_INTERVAL] (-12..=12), within i8 range
    let interval = i32_to_i8_clamped(normal_value_to_signed_integer_range(
        normal_value,
        i32::from(Defaults::OSCILLATOR_COURSE_TUNE_MIN_INTERVAL),
        i32::from(Defaults::OSCILLATOR_COURSE_TUNE_MAX_INTERVAL),
    ));

    parameters.course_tune.store(interval);
    interval
}

pub fn set_oscillator_wave_shape(parameters: &OscillatorParameters, normal_value: f32) -> u8 {
    let wave_shape_index = normal_value_to_wave_shape_index(normal_value);
    parameters.wave_shape_index.store(wave_shape_index, Relaxed);
    wave_shape_index
}

pub fn set_effect_is_enabled(
    parameters: &[EffectParameters],
    effect: EffectIndex,
    is_enabled: bool,
) {
    parameters[effect as usize]
        .is_enabled
        .store(is_enabled, Relaxed);
}

pub fn set_effect_parameter(
    parameters: &[EffectParameters],
    effect: EffectIndex,
    parameter_index: i32,
    value: f32,
) {
    // parameter_index is a Slint UI-sourced effect parameter slot, always non-negative and bounded by array size
    #[allow(clippy::cast_sign_loss)]
    parameters[effect as usize].parameters[parameter_index as usize].store(value);
}

/// Applies every field of the preset onto the live module parameters
pub fn set_module_parameters_from_preset(
    parameters: &Arc<ModuleParameters>,
    preset: &ModuleParameters,
) {
    log::info!(target: "synthesizer::parameters", "Applying preset parameters to synthesizer modules");
    parameters.filter.assign_from(&preset.filter);
    parameters.mixer.assign_from(&preset.mixer);
    parameters.keyboard.assign_from(&preset.keyboard);
    parameters.lfos.iter().enumerate().for_each(|(index, lfo)| {
        lfo.assign_from(&preset.lfos[index]);
    });
    parameters
        .envelopes
        .iter()
        .enumerate()
        .for_each(|(index, envelope)| {
            envelope.assign_from(&preset.envelopes[index]);
        });
    parameters
        .oscillators
        .iter()
        .enumerate()
        .for_each(|(index, oscillator)| {
            oscillator.assign_from(&preset.oscillators[index]);
        });
    parameters.mod_matrix.routes.iter().for_each(|route| {
        if let Some(route_destination) = Destination::from_repr(route.destination.load(Relaxed)) {
            let source = preset
                .mod_matrix
                .source_from_destination(route_destination)
                .load(Relaxed);

            route.source.store(source, Relaxed);
        }
    });
    parameters
        .effects
        .iter()
        .enumerate()
        .for_each(|(index, effect)| {
            if index < preset.effects.len() {
                effect.assign_from(&preset.effects[index]);
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synthesizer::patches::{parse_patch_str, system_patches};
    use accsyn_core::math::f32s_are_equal;
    use serde_json::Value;

    /// Looks up a factory patch by a substring of its name (names carry a trailing `*`, e.g.
    /// `"Acid Squelch*"`) and parses it through the real TOML patch-load path. Panics with the
    /// available names if not found, so a typo doesn't fail as a confusing parse error instead.
    fn parse_patch(name_substring: &str) -> ModuleParameters {
        let (name, content) = system_patches()
            .iter()
            .find(|(name, _)| name.contains(name_substring))
            .unwrap_or_else(|| {
                let available: Vec<&str> = system_patches().iter().map(|(name, _)| *name).collect();
                panic!("no system patch named like '{name_substring}'; available: {available:?}")
            });
        parse_patch_str(content)
            .unwrap_or_else(|err| panic!("factory patch '{name}' failed to parse: {err}"))
    }

    /// `clock` is intentionally never copied by `set_module_parameters_from_preset` — it's live
    /// MIDI-clock state, not a per-patch value (see `AGENTS.md`). `filter.current_note_number` is
    /// the same shape: live per-note key-tracking state (`FilterParameters::assign_from` skips it
    /// deliberately), not a persisted preset field. Strip both before a whole-struct equality
    /// check so intentional omissions don't look like missed fields.
    fn without_live_state(value: &Value) -> Value {
        let mut value = value.clone();
        if let Some(object) = value.as_object_mut() {
            object.remove("clock");
            if let Some(filter) = object.get_mut("filter").and_then(Value::as_object_mut) {
                filter.remove("current_note_number");
            }
        }
        value
    }

    /// Exercises the real, production `set_module_parameters_from_preset` (not a duplicated
    /// stand-in) with two distinct factory patches: one as the incoming preset, the other as the
    /// live destination's starting values. A whole-struct JSON comparison (rather than a
    /// field-by-field walk) means this test automatically covers any field added to
    /// `ModuleParameters` in the future — if a new field is ever added without also wiring it into
    /// this function's assignment chain, the destination will silently keep its starting value and
    /// this equality check will catch the drift.
    #[test]
    fn set_module_parameters_from_preset_copies_every_persistent_field() {
        let preset = parse_patch("Acid Squelch");
        let destination = Arc::new(parse_patch("Deep Bass"));

        assert_ne!(
            serde_json::to_value(&preset).unwrap(),
            serde_json::to_value(destination.as_ref()).unwrap(),
            "test fixtures must start out different from each other, otherwise this test cannot \
             prove that anything was actually copied"
        );

        // Fixture patches are typically saved with the same default clock/note-tracking values,
        // since those are live state rather than something a user tunes per-patch. Force sentinel
        // values here so the untouched-assertions below can't pass by fixture coincidence.
        destination.clock.bpm.store(200, Relaxed);
        destination.filter.current_note_number.store(99, Relaxed);
        assert_ne!(
            destination.clock.bpm.load(Relaxed),
            preset.clock.bpm.load(Relaxed),
            "sentinel clock bpm must differ from the preset's"
        );
        assert_ne!(
            destination.filter.current_note_number.load(Relaxed),
            preset.filter.current_note_number.load(Relaxed),
            "sentinel current_note_number must differ from the preset's"
        );

        // Both "Acid Squelch" and "Deep Bass" happen to have `thirty_second_notes = 32` on both
        // LFOs (their default), so the whole-struct equality check below would pass even if
        // `assign_from` never copied this field — which is exactly what happened: a missing
        // `thirty_second_notes` copy in `LfoParameters::assign_from` was undetected by this test
        // for that reason, and only found via live reproduction. Force sentinel values here too,
        // for the same coincidence-proofing reason as clock/current_note_number above.
        for lfo in &destination.lfos {
            lfo.thirty_second_notes.store(777, Relaxed);
        }
        for (index, lfo) in destination.lfos.iter().enumerate() {
            assert_ne!(
                lfo.thirty_second_notes.load(Relaxed),
                preset.lfos[index].thirty_second_notes.load(Relaxed),
                "sentinel thirty_second_notes must differ from the preset's for lfo index {index}"
            );
        }

        let destination_clock_before = serde_json::to_value(&destination.clock).unwrap();
        let destination_current_note_before = destination.filter.current_note_number.load(Relaxed);

        set_module_parameters_from_preset(&destination, &preset);

        let preset_value = without_live_state(&serde_json::to_value(&preset).unwrap());
        let destination_value =
            without_live_state(&serde_json::to_value(destination.as_ref()).unwrap());
        assert_eq!(
            destination_value, preset_value,
            "every persistent field should now match the preset that was applied"
        );

        let destination_clock_after = serde_json::to_value(&destination.clock).unwrap();
        assert_eq!(
            destination_clock_after, destination_clock_before,
            "clock is live MIDI-clock state and must not be overwritten by a preset load"
        );
        assert_eq!(
            destination.filter.current_note_number.load(Relaxed),
            destination_current_note_before,
            "filter.current_note_number is live per-note key-tracking state and must not be \
             overwritten by a preset load"
        );
    }

    /// A patch saved before an effect was added to the chain has fewer `effects` entries than a
    /// currently-running synthesizer's live parameters. Production guards this with
    /// `if index < preset.effects.len()` in the effects-assignment loop; this pins that guard
    /// against the real function, distinguishing effect slots that should be overwritten from the
    /// tail that has no counterpart in the historical preset and must be left alone.
    #[test]
    fn set_module_parameters_from_preset_leaves_effects_beyond_a_historical_preset_untouched() {
        let mut preset = parse_patch("Acid Squelch");
        let historical_effect_count = 5;
        preset.effects.truncate(historical_effect_count);

        let destination = Arc::new(parse_patch("Deep Bass"));
        assert!(
            destination.effects.len() > historical_effect_count,
            "test setup assumption: the live effects chain must be larger than the historical \
             preset's, otherwise this test cannot exercise the guard"
        );

        let untouched_before: Vec<Value> = destination.effects[historical_effect_count..]
            .iter()
            .map(|effect| serde_json::to_value(effect).unwrap())
            .collect();

        set_module_parameters_from_preset(&destination, &preset);

        for index in 0..historical_effect_count {
            assert_eq!(
                serde_json::to_value(&destination.effects[index]).unwrap(),
                serde_json::to_value(&preset.effects[index]).unwrap(),
                "effect slot {index} has a counterpart in the historical preset and should have \
                 been copied"
            );
        }

        for (offset, expected_before) in untouched_before.iter().enumerate() {
            let index = historical_effect_count + offset;
            assert_eq!(
                &serde_json::to_value(&destination.effects[index]).unwrap(),
                expected_before,
                "effect slot {index} has no counterpart in the historical preset and must be \
                 left untouched"
            );
        }
    }

    #[test]
    fn set_lfo_center_value_maps_normal_range_to_signed_range_and_returns_stored_value() {
        let cases = [(0.0, -1.0), (0.5, 0.0), (1.0, 1.0)];

        for (normal_value, expected) in cases {
            let parameters = LfoParameters::default();

            let result = set_lfo_center_value(&parameters, normal_value);

            assert!(
                f32s_are_equal(result, expected),
                "Normal {normal_value}: Expected: {expected}, got: {result:?}"
            );
            let stored = parameters.center_value.load();
            assert!(
                f32s_are_equal(stored, expected),
                "Normal {normal_value}: Stored value should match returned. Expected: {expected}, got: {stored:?}"
            );
        }
    }

    #[test]
    fn set_lfo_range_scales_normal_value_by_max_range_and_returns_stored_value() {
        let cases = [
            (0.0, 0.0),
            (0.5, Defaults::LFO_MAX_RANGE / 2.0),
            (1.0, Defaults::LFO_MAX_RANGE),
        ];

        for (normal_value, expected) in cases {
            let parameters = LfoParameters::default();

            let result = set_lfo_range(&parameters, normal_value);

            assert!(
                f32s_are_equal(result, expected),
                "Normal {normal_value}: Expected: {expected}, got: {result:?}"
            );
            let stored = parameters.range.load();
            assert!(
                f32s_are_equal(stored, expected),
                "Normal {normal_value}: Stored value should match returned. Expected: {expected}, got: {stored:?}"
            );
        }
    }
}
