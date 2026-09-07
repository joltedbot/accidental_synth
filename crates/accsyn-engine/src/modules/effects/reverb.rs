use crate::modules::effects;
use crate::modules::effects::constants::{
    DELAY_SMOOTHING_FACTOR, MAX_DELAY_SAMPLES, MIN_DELAY_SAMPLES,
};
use crate::modules::effects::{AudioEffect, Parameters, wet_dry_blend};
use accsyn_core::casting::f32_to_usize_clamped;

// Ensure MAX_DELAY_SAMPLES is a power of 2 to guarantee the bitwise wrapping logic is safe
const _: () = assert!(MAX_DELAY_SAMPLES.is_power_of_two());
const SIZE_FLOOR: f32 = 0.2;
const SIZE_RANGE: f32 = 0.6;
const LENGTH_COEFFICIENT: f32 = 0.6;
const AMOUNT_COEFFICIENT: f32 = 0.5;

struct DelayLine {
    buffer: Vec<f32>,
    base_delay_sample_count: f32,
    decay: f32,
    current_delay_sample_index: f32,
    previous_output: f32,
}

impl DelayLine {
    pub fn delayed_sample_count(&mut self, size: f32, sample_rate: f32) -> usize {
        let new_base_delay_sample_count = samples_from_milliseconds(
            self.base_delay_sample_count.mul_add(size, SIZE_FLOOR),
            sample_rate,
        );
        self.current_delay_sample_index = (new_base_delay_sample_count
            - self.current_delay_sample_index)
            .mul_add(DELAY_SMOOTHING_FACTOR, self.current_delay_sample_index);
        f32_to_usize_clamped(self.current_delay_sample_index.floor())
    }
}

impl Default for DelayLine {
    fn default() -> Self {
        // MIN_DELAY_SAMPLES is a small constant (delay samples count) that is within f32 precision
        #[allow(clippy::cast_precision_loss)]
        let current_delay_samples = MIN_DELAY_SAMPLES as f32;

        Self {
            buffer: vec![0.0; MAX_DELAY_SAMPLES as usize],
            base_delay_sample_count: 101.0,
            decay: 0.4,
            current_delay_sample_index: current_delay_samples,
            previous_output: 0.0,
        }
    }
}

pub struct Reverb {
    delay_line1: DelayLine,
    delay_line2: DelayLine,
    delay_line3: DelayLine,
    delay_line4: DelayLine,
    write_index: usize,
    is_enabled: bool,
    sample_rate: f32,
}

impl Reverb {
    pub fn new(sample_rate: u32) -> Self {
        log::debug!(target: "synthesizer::effects::reverb", "Constructing Reverb Effect Module");

        let delay_line1 = DelayLine {
            base_delay_sample_count: 101.0,
            decay: 0.4,
            ..Default::default()
        };

        let delay_line2 = DelayLine {
            base_delay_sample_count: 143.0,
            decay: 0.37,
            ..Default::default()
        };

        let delay_line3 = DelayLine {
            base_delay_sample_count: 165.0,
            decay: 0.333,
            ..Default::default()
        };

        let delay_line4 = DelayLine {
            base_delay_sample_count: 177.0,
            decay: 0.3,
            ..Default::default()
        };

        // Sample rate is constrained by a max sample rate constant that is within f32 precision
        #[allow(clippy::cast_precision_loss)]
        let sample_rate = sample_rate as f32;

        Self {
            delay_line1,
            delay_line2,
            delay_line3,
            delay_line4,
            write_index: 0,
            is_enabled: false,
            sample_rate: sample_rate,
        }
    }

    fn reset(&mut self) {
        self.delay_line1.buffer.fill(0.0);
        self.delay_line2.buffer.fill(0.0);
        self.delay_line3.buffer.fill(0.0);
        self.delay_line4.buffer.fill(0.0);
        self.write_index = 0;
        // MIN_DELAY_SAMPLES is a small constant (delay samples count), within f32 precision
        #[allow(clippy::cast_precision_loss)]
        let current_delay_samples = MIN_DELAY_SAMPLES as f32;
        self.delay_line1.current_delay_sample_index = current_delay_samples;
        self.delay_line2.current_delay_sample_index = current_delay_samples;
        self.delay_line3.current_delay_sample_index = current_delay_samples;
        self.delay_line4.current_delay_sample_index = current_delay_samples;
    }
}

impl AudioEffect for Reverb {
    fn process_samples(&mut self, samples: (f32, f32), effect: &Parameters) -> (f32, f32) {
        if self.is_enabled && !effect.is_enabled {
            self.reset();
        }

        self.is_enabled = effect.is_enabled;

        if !self.is_enabled {
            return samples;
        }

        let amount = effect.parameters[0] * AMOUNT_COEFFICIENT;
        let size = effect.parameters[1].mul_add(SIZE_RANGE, SIZE_FLOOR);
        let length = effect.parameters[2] * LENGTH_COEFFICIENT;

        let buffer_len = MAX_DELAY_SAMPLES as usize;

        let delay_line1_new_index = self
            .delay_line1
            .delayed_sample_count(size, self.sample_rate);
        let interpolated_samples_1 = delayed_sample_from_buffer(
            &mut self.delay_line1,
            self.write_index,
            delay_line1_new_index,
        );
        let delay_line2_new_index = self
            .delay_line2
            .delayed_sample_count(size, self.sample_rate);
        let interpolated_samples_2 = delayed_sample_from_buffer(
            &mut self.delay_line2,
            self.write_index,
            delay_line2_new_index,
        );
        let delay_line3_new_index = self
            .delay_line3
            .delayed_sample_count(size, self.sample_rate);
        let interpolated_samples_3 = delayed_sample_from_buffer(
            &mut self.delay_line3,
            self.write_index,
            delay_line3_new_index,
        );
        let delay_line4_new_index = self
            .delay_line4
            .delayed_sample_count(size, self.sample_rate);
        let interpolated_samples_4 = delayed_sample_from_buffer(
            &mut self.delay_line4,
            self.write_index,
            delay_line4_new_index,
        );

        let (output_left, output_right) = wet_dry_blend(
            samples,
            (interpolated_samples_1, interpolated_samples_2),
            amount,
        );

        let cross_coupling_matrix1 = [
            output_left + output_right,
            output_left - output_right,
            interpolated_samples_3 + interpolated_samples_4,
            interpolated_samples_3 - interpolated_samples_4,
        ];

        let cross_coupling_matrix2 = [
            cross_coupling_matrix1[0] + cross_coupling_matrix1[2],
            cross_coupling_matrix1[1] + cross_coupling_matrix1[3],
            cross_coupling_matrix1[0] - cross_coupling_matrix1[2],
            cross_coupling_matrix1[1] - cross_coupling_matrix1[3],
        ];

        self.delay_line1.previous_output = cross_coupling_matrix2[0];
        self.delay_line2.previous_output = cross_coupling_matrix2[1];
        self.delay_line3.previous_output = cross_coupling_matrix2[2];
        self.delay_line4.previous_output = cross_coupling_matrix2[3];

        self.delay_line1.buffer[self.write_index] =
            self.delay_line1.previous_output * self.delay_line1.decay * (1.0 + length);
        self.delay_line2.buffer[self.write_index] =
            self.delay_line2.previous_output * self.delay_line2.decay * (1.0 + length);
        self.delay_line3.buffer[self.write_index] =
            self.delay_line3.previous_output * self.delay_line3.decay * (1.0 + length);
        self.delay_line4.buffer[self.write_index] =
            self.delay_line4.previous_output * self.delay_line4.decay * (1.0 + length);

        self.write_index = (self.write_index + 1) & (buffer_len - 1);

        (output_left, output_right)
    }
}

fn delayed_sample_from_buffer(
    delay_line: &mut DelayLine,
    write_index: usize,
    new_sample_index: usize,
) -> f32 {
    let buffer_len = MAX_DELAY_SAMPLES as usize;
    // MAX_DELAY_SAMPLES is a small constant that constrains the buffers size that is within f32 precision
    #[allow(clippy::cast_precision_loss)]
    let fractional_index = delay_line.current_delay_sample_index - new_sample_index as f32;
    let read_index = (write_index + buffer_len - new_sample_index) & (buffer_len - 1);
    let read_index_next = (read_index + buffer_len - 1) & (buffer_len - 1);
    let buffer_sample = delay_line.buffer[read_index];
    let buffer_sample_next = delay_line.buffer[read_index_next];
    effects::interpolate_single_sample(buffer_sample, buffer_sample_next, fractional_index)
}

fn samples_from_milliseconds(milliseconds: f32, sample_rate: f32) -> f32 {
    let seconds = milliseconds * 0.001;
    (seconds * sample_rate).floor()
}
