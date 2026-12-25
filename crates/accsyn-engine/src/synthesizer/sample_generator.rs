use crate::modules::amplifier::amplify_stereo;
use crate::modules::effects::Effects;
use crate::modules::filter::Filter;
use crate::modules::mixer::{MixerInput, output_mix, quad_mix};
use crate::modules::mod_matrix::{Destination, ModMatrix};
use crate::modules::oscillator::{HardSyncRole, Oscillator, WaveShape};
use crate::modules::output_filter::OutputFilter;
use crate::synthesizer;
use crate::synthesizer::constants::SAMPLE_PRODUCER_LOOP_SLEEP_DURATION_MICROSECONDS;
use crate::synthesizer::{CurrentNote, ModuleParameters};
use accsyn_core::audio_events::OutputStreamParameters;
use accsyn_core::math::load_f32_from_atomic_u32;
use accsyn_core::synth_events::{EnvelopeIndex, LfoIndex, OscillatorIndex};
use anyhow::Result;
use crossbeam_channel::Receiver;
use rtrb::Producer;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering::Relaxed;
use std::thread;
use std::time::Duration;

struct Modules {
    filter: Filter,
    effects: Effects,
    mod_matrix: ModMatrix,
    oscillators: [Oscillator; 4],
    #[cfg(debug_assertions)]
    profile_counter: u64,
}

/// Creates the synthesizer audio sample generation process thread
///
/// # Errors
///
/// Returns an error if the new sample ring buffer channel receiver is not connected before it tries to start the
/// thread or if the thread cannot be spawned
pub fn sample_generator(
    sample_buffer_receiver: Receiver<Producer<f32>>,
    output_stream_parameters: OutputStreamParameters,
    current_note: &Arc<CurrentNote>,
    module_parameters: &Arc<ModuleParameters>,
) -> Result<()> {
    let current_note = current_note.clone();
    let module_parameters = module_parameters.clone();

    log::debug!(target: "synthesizer::sample_generator", "Blocking till we receive a sample buffer producer from the audio module");
    let sample_buffer = sample_buffer_receiver.recv()?;
    log::debug!(target: "synthesizer::sample_generator", "Sample buffer producer received from the audio module");

    thread::spawn(move || {
        generate_audio_samples(
            &sample_buffer_receiver,
            &output_stream_parameters,
            &current_note,
            &module_parameters,
            sample_buffer,
        );
    });

    log::info!(target: "synthesizer::sample_generator", "Synthesizer audio loop was successfully created.");

    Ok(())
}

// This is the core audio hot path for the application and needs to avoid extra allocations and calls.
// The logic is linear and clear
#[allow(clippy::too_many_lines)]
fn generate_audio_samples(
    sample_buffer_receiver: &Receiver<Producer<f32>>,
    output_stream_parameters: &OutputStreamParameters,
    current_note: &Arc<CurrentNote>,
    module_parameters: &Arc<ModuleParameters>,
    mut sample_buffer: Producer<f32>,
) {
    let sample_rate = output_stream_parameters.sample_rate.load(Relaxed);
    log::info!(target: "synthesizer::sample_generator", "Creating the synthesizer audio loop at sample rate: {sample_rate}");

    let mut previous_sample_rate = 0;
    let mut previous_buffer_size = 0;

    let mut modules = initialize_synth_modules(sample_rate);

    let mut current_buffer_size = output_stream_parameters.buffer_size.load(Relaxed);
    let mut stereo_buffer_size = current_buffer_size as usize * 2;
    let mut local_buffer = Vec::<f32>::with_capacity(stereo_buffer_size);
    let mut output_filter = OutputFilter::new(sample_rate);

    loop {
        #[cfg(debug_assertions)]
        let profile_start = std::time::Instant::now();

        current_buffer_size = output_stream_parameters.buffer_size.load(Relaxed);
        stereo_buffer_size = current_buffer_size as usize * 2;

        let current_sample_rate = output_stream_parameters.sample_rate.load(Relaxed);
        if current_sample_rate != previous_sample_rate {
            log::info!(
                target: "synthesizer::sample_generator",
                "Sample rate changed from {previous_sample_rate} Hz to {current_sample_rate} Hz. Reinitializing modules."
            );

            modules = initialize_synth_modules(current_sample_rate);
            previous_sample_rate = current_sample_rate;
        }

        if current_buffer_size != previous_buffer_size {
            log::info!(
                target: "synthesizer::sample_generator",
                "Buffer size changed from {previous_buffer_size} samples to {current_buffer_size} samples."
            );

            if stereo_buffer_size > local_buffer.capacity() {
                local_buffer.reserve(stereo_buffer_size - local_buffer.len());
            }

            previous_buffer_size = current_buffer_size;
        }

        // Process the module parameters per buffer
        modules
            .mod_matrix
            .amp_envelope
            .set_parameters(&module_parameters.envelopes[EnvelopeIndex::Amp as usize]);
        modules
            .mod_matrix
            .vibrato_lfo
            .set_parameters(&module_parameters.lfos[LfoIndex::Vibrato as usize]);
        modules
            .mod_matrix
            .filter_envelope
            .set_parameters(&module_parameters.envelopes[EnvelopeIndex::Filter as usize]);
        modules
            .mod_matrix
            .envelope1
            .set_parameters(&module_parameters.envelopes[EnvelopeIndex::Envelope1 as usize]);
        modules
            .mod_matrix
            .envelope2
            .set_parameters(&module_parameters.envelopes[EnvelopeIndex::Envelope2 as usize]);
        modules
            .mod_matrix
            .lfo1
            .set_parameters(&module_parameters.lfos[LfoIndex::Lfo1 as usize]);
        modules
            .mod_matrix
            .lfo2
            .set_parameters(&module_parameters.lfos[LfoIndex::Lfo2 as usize]);
        modules.filter.set_parameters(&module_parameters.filter);
        modules.effects.set_parameters(&module_parameters.effects);
        modules
            .mod_matrix
            .set_parameters(&module_parameters.mod_matrix);
        modules
            .mod_matrix
            .set_mod_wheel(module_parameters.keyboard.mod_wheel_amount.load());
        modules
            .mod_matrix
            .set_aftertouch(module_parameters.keyboard.aftertouch_amount.load());

        for (index, oscillator) in modules.oscillators.iter_mut().enumerate() {
            oscillator.set_parameters(&module_parameters.oscillators[index]);
            oscillator.tune(current_note.midi_note.load(Relaxed));
        }

        // Begin processing the audio buffer
        let mut quad_mixer_inputs: [MixerInput; 4] =
            synthesizer::create_quad_mixer_inputs(module_parameters);

        let amp_envelope_mod_source = module_parameters
            .mod_matrix
            .source_from_destination(Destination::Amplifier)
            .load(Relaxed);
        let clipper_boost_source = module_parameters
            .mod_matrix
            .source_from_destination(Destination::OscClipperBoost)
            .load(Relaxed);
        let pitch_envelope_source = module_parameters
            .mod_matrix
            .source_from_destination(Destination::OscPitchEG)
            .load(Relaxed);
        let pwm_source = module_parameters
            .mod_matrix
            .source_from_destination(Destination::OscShapeSpecific)
            .load(Relaxed);
        let vibrato_source = module_parameters
            .mod_matrix
            .source_from_destination(Destination::Vibrato)
            .load(Relaxed);
        let vibrato_amount_source = module_parameters
            .mod_matrix
            .source_from_destination(Destination::VibratoAmount)
            .load(Relaxed);
        let filter_envelope_source = module_parameters
            .mod_matrix
            .source_from_destination(Destination::FilterCutoffEG)
            .load(Relaxed);
        let filter_cutoff_source = module_parameters
            .mod_matrix
            .source_from_destination(Destination::FilterCutoff)
            .load(Relaxed);
        let filter_resonance_source = module_parameters
            .mod_matrix
            .source_from_destination(Destination::FilterResonance)
            .load(Relaxed);
        let sample_and_hold_input_source = module_parameters
            .mod_matrix
            .source_from_destination(Destination::SampleAndHoldInput)
            .load(Relaxed);
        modules
            .mod_matrix
            .set_sample_and_hold_input_source(sample_and_hold_input_source);
        let sample_and_hold_clock_source = module_parameters
            .mod_matrix
            .source_from_destination(Destination::SampleAndHoldClock)
            .load(Relaxed);
        modules
            .mod_matrix
            .set_sample_and_hold_clock_source(sample_and_hold_clock_source);
        let quad_mixer_sub_source = module_parameters
            .mod_matrix
            .source_from_destination(Destination::QuadMixerInputSub)
            .load(Relaxed);
        let quad_mixer_one_source = module_parameters
            .mod_matrix
            .source_from_destination(Destination::QuadMixerInputOne)
            .load(Relaxed);
        let quad_mixer_two_source = module_parameters
            .mod_matrix
            .source_from_destination(Destination::QuadMixerInputTwo)
            .load(Relaxed);
        let quad_mixer_three_source = module_parameters
            .mod_matrix
            .source_from_destination(Destination::QuadMixerInputThree)
            .load(Relaxed);
        let portamento_time_source = module_parameters
            .mod_matrix
            .source_from_destination(Destination::PortamentoTime)
            .load(Relaxed);

        let output_level = module_parameters.mixer.level.load();
        let output_balance = module_parameters.mixer.balance.load();
        let output_is_muted = module_parameters.mixer.is_muted.load(Relaxed);
        let velocity = load_f32_from_atomic_u32(&current_note.velocity);
        modules.mod_matrix.set_velocity(velocity);

        let output_soft_clip_is_enabled =
            module_parameters.mixer.soft_clip_is_enabled.load(Relaxed);

        // Begin processing sample by sample rather than buffer by buffer
        while local_buffer.len() < stereo_buffer_size {
            modules
                .mod_matrix
                .filter_envelope
                .check_gate(&module_parameters.envelopes[EnvelopeIndex::Filter as usize].gate_flag);
            modules
                .mod_matrix
                .amp_envelope
                .check_gate(&module_parameters.envelopes[EnvelopeIndex::Amp as usize].gate_flag);
            modules.mod_matrix.envelope1.check_gate(
                &module_parameters.envelopes[EnvelopeIndex::Envelope1 as usize].gate_flag,
            );
            modules.mod_matrix.envelope2.check_gate(
                &module_parameters.envelopes[EnvelopeIndex::Envelope2 as usize].gate_flag,
            );

            modules.mod_matrix.generate();

            let pitch_envelope_value = modules
                .mod_matrix
                .modulate(pitch_envelope_source)
                .unwrap_or_default();

            let clipper_boost_modulation = modules
                .mod_matrix
                .modulate(clipper_boost_source)
                .unwrap_or_default();

            for oscillator in &mut modules.oscillators {
                oscillator.set_clipper_boost_modulation(clipper_boost_modulation);
            }

            let pwm_value = modules.mod_matrix.modulate(pwm_source);

            let portamento_time_value = modules.mod_matrix.modulate(portamento_time_source);

            let vibrato_amount = modules
                .mod_matrix
                .modulate(vibrato_amount_source)
                .unwrap_or_default();
            let vibrato_value = modules.mod_matrix.modulate(vibrato_source);

            for (index, input) in quad_mixer_inputs.iter_mut().enumerate() {
                modules.oscillators[index].set_vibrato_amount(vibrato_amount);
                modules.oscillators[index].set_portamento_time_mod_amount(portamento_time_value);
                let pitch_envelope_amount = module_parameters.oscillators[index]
                    .pitch_envelope_amount
                    .load();
                input.sample = modules.oscillators[index].generate(
                    vibrato_value,
                    pwm_value,
                    Some(pitch_envelope_value * pitch_envelope_amount),
                );
            }

            // Any per-oscillator processing should happen before this stereo mix down
            let quad_mixer_modulation = [
                modules.mod_matrix.modulate(quad_mixer_sub_source),
                modules.mod_matrix.modulate(quad_mixer_one_source),
                modules.mod_matrix.modulate(quad_mixer_two_source),
                modules.mod_matrix.modulate(quad_mixer_three_source),
            ];
            let (oscillator_mix_left, oscillator_mix_right) =
                quad_mix(quad_mixer_inputs, &quad_mixer_modulation);

            let amp_envelope_value = modules.mod_matrix.modulate(amp_envelope_mod_source);

            let (left_envelope_sample, right_envelope_sample) = amplify_stereo(
                oscillator_mix_left,
                oscillator_mix_right,
                Some(velocity),
                amp_envelope_value,
            );

            let mut filter_envelope_value = modules
                .mod_matrix
                .modulate(filter_envelope_source)
                .unwrap_or_default();
            let filter_modulation_value = modules.mod_matrix.modulate(filter_cutoff_source);

            let resonance_modulation_value = modules.mod_matrix.modulate(filter_resonance_source);

            if modules.mod_matrix.filter_envelope.get_is_inverted() {
                filter_envelope_value -= 1.0;
            }

            let (filtered_left, filtered_right) = modules.filter.process(
                left_envelope_sample,
                right_envelope_sample,
                filter_envelope_value,
                filter_modulation_value,
                resonance_modulation_value,
            );

            let (mut effected_left, mut effected_right) =
                modules.effects.process((filtered_left, filtered_right));

            if module_parameters.keyboard.polarity_flipped.load(Relaxed) {
                effected_left *= -1.0;
                effected_right *= -1.0;
            }

            // Final output level control
            let (mut output_left, mut output_right) = output_mix(
                (effected_left, effected_right),
                output_level,
                output_balance,
                output_is_muted,
            );

            // Clean up any unwanted sub 20hz frequencies crated in the effects chain
            (output_left, output_right) = output_filter.process((output_left, output_right));

            // Provide soft clipping protection on the output signal to prevent > 0 dbfs signals going to the output
            if output_soft_clip_is_enabled {
                output_left = output_soft_clip(output_left);
                output_right = output_soft_clip(output_right);
            }

            local_buffer.push(output_left);
            local_buffer.push(output_right);
        }

        // Add a performance counter in debug builds only. use RUST_LOG=hot_loop cargo run to print perf data
        #[cfg(debug_assertions)]
        {
            modules.profile_counter += 1;
            if modules.profile_counter.is_multiple_of(500) {
                let budget_us =
                    f64::from(current_buffer_size) / f64::from(current_sample_rate) * 1_000_000.0;
                let elapsed_us = profile_start.elapsed().as_micros();
                // elapsed_us is a profiling microsecond count; u128→f64 precision loss is acceptable for a percentage log
                #[allow(clippy::cast_precision_loss)]
                let elapsed_us_f64 = elapsed_us as f64;
                log::debug!(target: "hot_loop",
                    "sample_generator: {}μs / {:.0}μs budget ({:.1}%)",
                    elapsed_us,
                    budget_us,
                    elapsed_us_f64 / budget_us * 100.0
                );
            }
        }

        // Wait for sample_buffer to have enough capacity to accept local_buffer, then break to restart the main loop
        loop {
            // Check for a new sample buffer producer
            if let Ok(new_sample_buffer) = sample_buffer_receiver.try_recv() {
                sample_buffer = new_sample_buffer;
                log::debug!(
                    target: "synthesizer::sample_generator",
                    "create_synthesizer(): Receive a new sample buffer. Replacing the old one"
                );
            }

            if let Ok(chunk) = sample_buffer.write_chunk_uninit(stereo_buffer_size) {
                _ = chunk.fill_from_iter(local_buffer.drain(..));
                break;
            }

            thread::sleep(Duration::from_micros(
                SAMPLE_PRODUCER_LOOP_SLEEP_DURATION_MICROSECONDS,
            ));
        }
    }
}

fn output_soft_clip(sample: f32) -> f32 {
    const THRESHOLD: f32 = 0.90;
    let abs_sample = sample.abs();
    if abs_sample <= THRESHOLD {
        return sample;
    }
    let clip_range = 1.0 - THRESHOLD;
    let excess = (abs_sample - THRESHOLD) / clip_range;
    let soft_clip = excess.tanh();
    sample.signum() * (THRESHOLD + clip_range * soft_clip)
}

fn initialize_synth_modules(sample_rate: u32) -> Modules {
    let mut modules = Modules {
        filter: Filter::new(sample_rate),
        effects: Effects::new(sample_rate),
        mod_matrix: ModMatrix::new(sample_rate),
        oscillators: [
            Oscillator::new(sample_rate, WaveShape::default()),
            Oscillator::new(sample_rate, WaveShape::default()),
            Oscillator::new(sample_rate, WaveShape::default()),
            Oscillator::new(sample_rate, WaveShape::default()),
        ],
        #[cfg(debug_assertions)]
        profile_counter: 0,
    };

    modules.oscillators[OscillatorIndex::Sub as usize].set_is_sub_oscillator(true);
    let oscillator_hard_sync_buffer = Arc::new(AtomicBool::new(false));
    modules.oscillators[OscillatorIndex::One as usize]
        .set_hard_sync_role(HardSyncRole::Source(oscillator_hard_sync_buffer.clone()));
    modules.oscillators[OscillatorIndex::Two as usize]
        .set_hard_sync_role(HardSyncRole::Synced(oscillator_hard_sync_buffer));

    modules
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::envelope::EnvelopeParameters;
    use crate::modules::oscillator::OscillatorParameters;
    use accsyn_core::math::f32s_are_equal;
    use std::sync::atomic::AtomicBool;

    // `initialize_synth_modules` is what runs on every live sample-rate change
    // (`generate_audio_samples`'s reinit branch above); these tests exercise only that function
    // and the modules it builds via their public API, without starting the audio thread.

    fn traces_are_equal(a: &[f32], b: &[f32]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(x, y)| f32s_are_equal(*x, *y))
    }

    #[test]
    fn initialize_synth_modules_produces_finite_output_at_supported_sample_rates() {
        for sample_rate in [44_100, 48_000] {
            let mut modules = initialize_synth_modules(sample_rate);

            for oscillator in &mut modules.oscillators {
                oscillator.set_frequency(220.0);
            }

            for _ in 0..64 {
                let amp_envelope_value = modules.mod_matrix.amp_envelope.generate();
                let filter_envelope_value = modules.mod_matrix.filter_envelope.generate();

                assert!(
                    amp_envelope_value.is_finite(),
                    "sample_rate {sample_rate}: amp envelope"
                );
                assert!(
                    filter_envelope_value.is_finite(),
                    "sample_rate {sample_rate}: filter envelope"
                );

                for (index, oscillator) in modules.oscillators.iter_mut().enumerate() {
                    let sample = oscillator.generate(None, None, None);
                    assert!(
                        sample.is_finite(),
                        "sample_rate {sample_rate}: oscillator[{index}]"
                    );
                }

                let (filtered_left, filtered_right) =
                    modules
                        .filter
                        .process(0.3, -0.3, filter_envelope_value, Some(0.0), None);
                assert!(filtered_left.is_finite() && filtered_right.is_finite());

                let (effected_left, effected_right) =
                    modules.effects.process((filtered_left, filtered_right));
                assert!(effected_left.is_finite() && effected_right.is_finite());
            }
        }
    }

    /// `level_increments_from_milliseconds` (`envelope.rs`) is a fixed per-sample increment
    /// derived from `milliseconds_per_sample = 1000.0 / sample_rate`, so an envelope reinitialized
    /// at a different sample rate should still take the same *wall-clock* time — a different
    /// *sample* count, proportional to the new rate — to complete its attack stage. This drives
    /// `initialize_synth_modules`'s `amp_envelope` directly (not a hand-derived formula) and finds
    /// the attack's completion by watching output stop rising, since a 0 sustain level guarantees
    /// the very next stage (decay) strictly decreases.
    fn samples_to_attack_peak(sample_rate: u32, attack_ms: u32) -> usize {
        let modules = initialize_synth_modules(sample_rate);
        let mut amp_envelope = modules.mod_matrix.amp_envelope;

        let parameters = EnvelopeParameters::default();
        parameters.attack_ms.store(attack_ms);
        parameters.decay_ms.store(50);
        parameters.sustain_level.store(0.0);
        amp_envelope.set_parameters(&parameters);

        parameters.gate_flag.store(1, Relaxed); // MidiGateEvent::GateOn
        amp_envelope.check_gate(&parameters.gate_flag);

        let mut previous = amp_envelope.generate();
        for sample_count in 1..=(sample_rate as usize) {
            let current = amp_envelope.generate();
            if current < previous {
                return sample_count;
            }
            previous = current;
        }
        panic!("attack stage did not complete within one second of samples");
    }

    #[test]
    fn amp_envelope_attack_timing_is_wall_clock_equivalent_across_sample_rates() {
        let attack_ms = 100;
        let samples_44_1k = samples_to_attack_peak(44_100, attack_ms);
        let samples_48k = samples_to_attack_peak(48_000, attack_ms);

        let expected_ratio = 48_000.0 / 44_100.0;
        #[allow(clippy::cast_precision_loss)]
        let actual_ratio = samples_48k as f32 / samples_44_1k as f32;
        assert!(
            (actual_ratio - expected_ratio).abs() < 0.01,
            "attack timing should scale with sample rate to represent the same wall-clock \
             duration: {samples_44_1k} samples at 44.1kHz, {samples_48k} samples at 48kHz \
             (ratio {actual_ratio}, expected ~{expected_ratio})"
        );
    }

    /// `initialize_synth_modules` wires oscillator `One` as the hard-sync `Source` and `Two` as
    /// the `Synced` target, sharing one `Arc<AtomicBool>` (see the end of this function). This
    /// confirms that wiring survives reinitialization by checking it functionally: `Two`'s output
    /// only diverges from an identically-configured, unsynced oscillator when `One` is actually
    /// driven (and therefore able to signal the shared buffer) — proving the two share state
    /// rather than each being wired to its own independent buffer.
    #[test]
    fn hard_sync_wiring_between_oscillator_one_and_two_survives_reinitialization() {
        let hard_sync_enabled = OscillatorParameters {
            hard_sync_enabled: AtomicBool::new(true),
            ..OscillatorParameters::default()
        };

        // Case 1: the Source oscillator (`One`) is never driven, so it can never signal the
        // shared buffer. The Synced oscillator (`Two`) should then behave exactly like an
        // unsynced oscillator with the same frequency.
        {
            let mut modules = initialize_synth_modules(48_000);
            modules.oscillators[OscillatorIndex::Two as usize].set_parameters(&hard_sync_enabled);
            modules.oscillators[OscillatorIndex::Two as usize].set_frequency(300.0);

            let mut control = Oscillator::new(48_000, WaveShape::default());
            control.set_frequency(300.0);

            let synced_trace: Vec<f32> = (0..200)
                .map(|_| {
                    modules.oscillators[OscillatorIndex::Two as usize].generate(None, None, None)
                })
                .collect();
            let control_trace: Vec<f32> = (0..200)
                .map(|_| control.generate(None, None, None))
                .collect();
            assert!(
                traces_are_equal(&synced_trace, &control_trace),
                "with the Source oscillator never driven, the Synced oscillator must behave \
                 like an unsynced one: got {synced_trace:?}, expected {control_trace:?}"
            );
        }

        // Case 2: driving the Source oscillator (`One`) through several full cycles must cause
        // the Synced oscillator (`Two`) to diverge from the same unsynced control — this can only
        // happen if `One`'s output actually reaches `Two` through the shared buffer wired in
        // `initialize_synth_modules`.
        {
            let mut modules = initialize_synth_modules(48_000);
            modules.oscillators[OscillatorIndex::One as usize].set_parameters(&hard_sync_enabled);
            modules.oscillators[OscillatorIndex::One as usize].set_frequency(500.0);
            modules.oscillators[OscillatorIndex::Two as usize].set_parameters(&hard_sync_enabled);
            modules.oscillators[OscillatorIndex::Two as usize].set_frequency(300.0);

            let mut control = Oscillator::new(48_000, WaveShape::default());
            control.set_frequency(300.0);

            let mut diverged = false;
            for _ in 0..200 {
                modules.oscillators[OscillatorIndex::One as usize].generate(None, None, None);
                let synced =
                    modules.oscillators[OscillatorIndex::Two as usize].generate(None, None, None);
                let control_sample = control.generate(None, None, None);
                if !f32s_are_equal(synced, control_sample) {
                    diverged = true;
                    break;
                }
            }
            assert!(
                diverged,
                "driving the Source oscillator should eventually reset the Synced oscillator's \
                 phase, diverging it from an unsynced control at the same frequency"
            );
        }
    }
}
