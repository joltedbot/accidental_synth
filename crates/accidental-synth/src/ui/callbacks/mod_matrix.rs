use crate::AccidentalSynth;
use accsyn_core::synth_events::SynthesizerUpdateEvents;
use crossbeam_channel::Sender;
use slint::Weak;

pub fn callback_mod_matrix_route_updated(
    ui_weak: &Weak<AccidentalSynth>,
    synthesizer_update_sender: Sender<SynthesizerUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_mod_matrix_route_updated(move |destination_index, source_index| {
            log::trace!(target: "ui::mod_matrix", "callback_mod_matrix_route_updated(): Sending \
            SynthesizerUpdateEvents::ModMatrixUpdateRoute : ({destination_index}, {source_index})");
            synthesizer_update_sender
                .send(SynthesizerUpdateEvents::ModMatrixUpdateRoute(
                    destination_index,
                    source_index,
                ))
                .expect(
                    "callback_mod_matrix_route_updated(): Could not send new \
            mod matrix route to the synthesizer module. Exiting.",
                );
        });
    }
}

pub fn callback_mod_matrix_sandh_speed_changed(
    ui_weak: &Weak<AccidentalSynth>,
    synthesizer_update_sender: Sender<SynthesizerUpdateEvents>,
) {
    if let Some(ui) = ui_weak.upgrade() {
        ui.on_sandh_speed_changed(move | speed| {
            log::trace!(target: "ui::mod_matrix", "callback_mod_matrix_sandh_speed_changed(): Sending \
            SynthesizerUpdateEvents::ModMatrixUpdateRoute : ({speed})");
            synthesizer_update_sender
                .send(SynthesizerUpdateEvents::ModMatrixSAndHSpeed(
                    speed
                ))
                .expect(
                    "callback_mod_matrix_route_updated(): Could not send new \
            mod matrix route to the synthesizer module. Exiting.",
                );
        });
    }
}
