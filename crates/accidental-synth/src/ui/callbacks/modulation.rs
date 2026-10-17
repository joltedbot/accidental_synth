use crate::AccidentalSynth;
use accsyn_core::synth_events::SynthesizerUpdateEvents;
use crossbeam_channel::Sender;
use slint::Weak;

pub fn callback_envelope_attack_changed(
    ui_weak: &Weak<AccidentalSynth>,
    synthesizer_update_sender: Sender<SynthesizerUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_envelope_attack_changed(move |envelope_index, milliseconds| {
            log::trace!(target: "ui::modulation", "callback_envelope_attack_changed(): Sending SynthesizerUpdateEvents::FilterEnvelopeAttack : ({envelope_index}, {milliseconds})");
            synthesizer_update_sender
                .send(SynthesizerUpdateEvents::FilterEnvelopeAttack(
                    envelope_index,
                    milliseconds,
                ))
                .expect(
                    "callback_envelope_attack_changed(): Could not send new \
            envelope attack to the synthesizer module.Exiting.",
                );
        });
    }
}

pub fn callback_envelope_decay_changed(
    ui_weak: &Weak<AccidentalSynth>,
    synthesizer_update_sender: Sender<SynthesizerUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_envelope_decay_changed(move |envelope_index, milliseconds| {
            log::trace!(target: "ui::modulation", "callback_envelope_decay_changed(): Sending SynthesizerUpdateEvents::FilterEnvelopeDecay : ({envelope_index}, {milliseconds})");
            synthesizer_update_sender
                .send(SynthesizerUpdateEvents::FilterEnvelopeDecay(
                    envelope_index,
                    milliseconds,
                ))
                .expect(
                    "callback_envelope_decay_changed(): Could not send new \
            envelope decay to the synthesizer module.Exiting.",
                );
        });
    }
}

pub fn callback_envelope_sustain_changed(
    ui_weak: &Weak<AccidentalSynth>,
    synthesizer_update_sender: Sender<SynthesizerUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_envelope_sustain_changed(move |envelope_index, level| {
            log::trace!(target: "ui::modulation", "callback_envelope_sustain_changed(): Sending SynthesizerUpdateEvents::FilterEnvelopeSustain : ({envelope_index}, {level})");
            synthesizer_update_sender
                .send(SynthesizerUpdateEvents::FilterEnvelopeSustain(
                    envelope_index,
                    level,
                ))
                .expect(
                    "callback_envelope_sustain_changed(): Could not send new \
            envelope sustain to the synthesizer module.Exiting.",
                );
        });
    }
}

pub fn callback_envelope_release_changed(
    ui_weak: &Weak<AccidentalSynth>,
    synthesizer_update_sender: Sender<SynthesizerUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_envelope_release_changed(move |envelope_index, milliseconds| {
            log::trace!(target: "ui::modulation", "callback_envelope_release_changed(): Sending SynthesizerUpdateEvents::FilterEnvelopeRelease : ({envelope_index}, {milliseconds})");
            synthesizer_update_sender
                .send(SynthesizerUpdateEvents::FilterEnvelopeRelease(
                    envelope_index,
                    milliseconds,
                ))
                .expect(
                    "callback_envelope_release_changed(): Could not send new \
            envelope release to the synthesizer module.Exiting.",
                );
        });
    }
}

pub fn callback_envelope_invert_changed(
    ui_weak: &Weak<AccidentalSynth>,
    synthesizer_update_sender: Sender<SynthesizerUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_envelope_invert_changed(move |envelope_index, is_inverted| {
            log::trace!(target: "ui::modulation", "callback_envelope_invert_changed(): Sending SynthesizerUpdateEvents::FilterEnvelopeInvert : ({envelope_index}, {is_inverted})");
            synthesizer_update_sender
                .send(SynthesizerUpdateEvents::FilterEnvelopeInvert(
                    envelope_index,
                    is_inverted,
                ))
                .expect(
                    "callback_envelope_invert_changed(): Could not send new \
            envelope inverted state to the synthesizer module.Exiting.",
                );
        });
    }
}

pub fn callback_envelope_legato_changed(
    ui_weak: &Weak<AccidentalSynth>,
    synthesizer_update_sender: Sender<SynthesizerUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_envelope_legato_changed(move |envelope_index, is_enabled| {
            log::trace!(target: "ui::modulation", "callback_envelope_legato_changed(): Sending \
            SynthesizerUpdateEvents::FilterEnvelopeLEgato : ({envelope_index}, {is_enabled})");
            synthesizer_update_sender
                .send(SynthesizerUpdateEvents::FilterEnvelopeLegato(
                    envelope_index,
                    is_enabled,
                ))
                .expect(
                    "callback_envelope_legato_amount_changed(): Could not send new \
            envelope legato state to the synthesizer module.Exiting.",
                );
        });
    }
}

pub fn callback_lfo_frequency_changed(
    ui_weak: &Weak<AccidentalSynth>,
    synthesizer_update_sender: Sender<SynthesizerUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_lfo_frequency_changed(move |lfo_index, normal_value| {
            log::trace!(target: "ui::modulation", "callback_lfo_frequency_changed(): Sending SynthesizerUpdateEvents::LfoFrequency : ({lfo_index}, {normal_value})");
            synthesizer_update_sender
                .send(SynthesizerUpdateEvents::LfoFrequency(
                    lfo_index,
                    normal_value,
                ))
                .expect(
                    "callback_filter_lfo_amount_changed(): Could not send new \
            LFO Frequency to the synthesizer module.Exiting.",
                );
        });
    }
}

pub fn callback_lfo_shape_changed(
    ui_weak: &Weak<AccidentalSynth>,
    synthesizer_update_sender: Sender<SynthesizerUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_lfo_shape_changed(move |lfo_index, shape_index| {
            log::trace!(target: "ui::modulation", "callback_lfo_shape_changed(): Sending SynthesizerUpdateEvents::LfoShapeIndex : ({lfo_index}, {shape_index})");
            synthesizer_update_sender
                .send(SynthesizerUpdateEvents::LfoShapeIndex(
                    lfo_index,
                    shape_index,
                ))
                .expect(
                    "callback_filter_lfo_amount_changed(): Could not send new \
            LFO shape index to the synthesizer module.Exiting.",
                );
        });
    }
}

pub fn callback_lfo_phase_changed(
    ui_weak: &Weak<AccidentalSynth>,
    synthesizer_update_sender: Sender<SynthesizerUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_lfo_phase_changed(move |lfo_index, phase| {
            log::trace!(target: "ui::modulation", "callback_lfo_phase_changed(): Sending SynthesizerUpdateEvents::LfoPhase : ({lfo_index}, {phase})");
            synthesizer_update_sender
                .send(SynthesizerUpdateEvents::LfoPhase(lfo_index, phase))
                .expect(
                    "callback_lfo_phase_changed(): Could not send new \
            LFO phase to the synthesizer module.Exiting.",
                );
        });
    }
}

pub fn callback_lfo_phase_reset(
    ui_weak: &Weak<AccidentalSynth>,
    synthesizer_update_sender: Sender<SynthesizerUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_lfo_phase_reset(move |lfo_index| {
            log::trace!(target: "ui::modulation", "callback_lfo_phase_reset(): Sending SynthesizerUpdateEvents::LfoPhaseReset : {lfo_index}");
            synthesizer_update_sender
                .send(SynthesizerUpdateEvents::LfoPhaseReset(lfo_index))
                .expect(
                    "callback_filter_lfo_amount_changed(): Could not send  \
            LFO phase reset command to the synthesizer module.Exiting.",
                );
        });
    }
}

pub fn callback_lfo_clock_sync_enabled(
    ui_weak: &Weak<AccidentalSynth>,
    synthesizer_update_sender: Sender<SynthesizerUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_lfo_clock_sync_enabled(move |lfo_index, is_enabled| {
            log::trace!(target: "ui::modulation", "callback_lfo_clock_sync_enabled(): Sending SynthesizerUpdateEvents::LfoClockSyncEnabled : ({lfo_index}, {is_enabled})");
            synthesizer_update_sender
                .send(SynthesizerUpdateEvents::LfoClockSyncEnabled(
                    lfo_index, is_enabled,
                ))
                .expect(
                    "callback_lfo_clock_sync_enabled(): Could not send new \
            LFO clock sync state to the synthesizer module.Exiting.",
                );
        });
    }
}

pub fn callback_lfo_key_sync_enabled(
    ui_weak: &Weak<AccidentalSynth>,
    synthesizer_update_sender: Sender<SynthesizerUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_lfo_key_sync_enabled(move |lfo_index, is_enabled| {
            log::trace!(target: "ui::modulation", "callback_lfo_key_sync_enabled(): Sending SynthesizerUpdateEvents::LfoKeySyncEnabled : ({lfo_index}, {is_enabled})");
            synthesizer_update_sender
                .send(SynthesizerUpdateEvents::LfoKeySyncEnabled(
                    lfo_index, is_enabled,
                ))
                .expect(
                    "callback_lfo_key_sync_enabled(): Could not send new \
            LFO key sync state to the synthesizer module.Exiting.",
                );
        });
    }
}

pub fn callback_lfo_center_value_changed(
    ui_weak: &Weak<AccidentalSynth>,
    synthesizer_update_sender: Sender<SynthesizerUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_lfo_center_value_changed(move |lfo_index, center_value| {
            log::trace!(target: "ui::modulation", "callback_lfo_center_value_reset(): Sending SynthesizerUpdateEvents::LfoCenterValueChanged : {lfo_index}");
            synthesizer_update_sender
                .send(SynthesizerUpdateEvents::LfoCenterValue(lfo_index, center_value))
                .expect(
                    "callback_lfo_center_value_changed(): Could not send  \
            LFO phase reset command to the synthesizer module.Exiting.",
                );
        });
    }
}

pub fn callback_lfo_range_changed(
    ui_weak: &Weak<AccidentalSynth>,
    synthesizer_update_sender: Sender<SynthesizerUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_lfo_range_changed(move |lfo_index, range| {
            log::trace!(target: "ui::modulation", "callback_lfo_range_reset(): Sending SynthesizerUpdateEvents::LfoRangeChanged : {lfo_index}");
            synthesizer_update_sender
                .send(SynthesizerUpdateEvents::LfoRange(lfo_index, range))
                .expect(
                    "callback_lfo_range_changed(): Could not send  \
            LFO phase reset command to the synthesizer module.Exiting.",
                );
        });
    }
}
