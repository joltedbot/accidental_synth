# Patch Format

## Overview

Patch files are TOML documents that capture the complete state of a synthesizer patch, including oscillator settings, filter parameters, envelope configurations, LFO modulation, mixer levels, keyboard response, and effects processing. They allow you to save, share, and recall synthesizer configurations.

It does not store the settings from the settings panel like midi channel or device as these are something that is likely to change from session to session.

Patches are stored in your user level library directory here: `~/Library/Application\ Support/AccidentalSynthesizer/patches/`

User patches are stored in TOML format text files so that they are human readable. You can manually create, edit, or delete files. Changes will be loaded when you restart the application. 

While manually creating and editing patches is in no way required to use the Accidental Synthesizer, it does give you a little more control and provides some creative opportunities that are not available in the UI.  For example, while the UI Portamento controls control all the oscillators at once, the patch files provide portamento controls per oscillator allowing you the freedom to set them all to unique values.

Get creative with it but be careful about the levels when combining effects as things could get very loud. Also some combinations will create very quiet or even no output. If that happens you might have to play with the settings in the UI until you get it where you needed it and then save that state as a new patch.

## Root Structure

A patch file is a TOML document with the following top-level tables:

- `[oscillator.<name>]` — one table per oscillator: `sub`, `one`, `two`, `three`
- `[keyboard]`
- `[mixer.output]` and `[mixer.oscillator.<name>]` — one table per oscillator: `sub`, `one`, `two`, `three`
- `[filter]`
- `[envelope.<name>]` — one table per envelope: `amp`, `filter`, `envelope1`, `envelope2`
- `[lfo.<name>]` — one table per LFO: `vibrato`, `lfo1`, `lfo2`
- `[mod_matrix.routes]` — which modulation source drives each destination (see [Modulation Matrix](#modulation-matrix))
- `[effect.<name>]` — one table per effect (15 total — see [Effects](#effects) for the full list of keys)

Any table or field that is missing falls back to its default (an absent effect table is a disabled effect, and an absent `[mod_matrix.routes]` route has no source), but it is best to include everything, as `init.toml` does. The following sections define the structure and valid ranges for each.

Because these are TOML tables keyed by name rather than a JSON array, tables may appear in any order in the file — position has no effect on behavior. This is a change from the old JSON format, where an effect's position in the `effects` array (not its `name` field) determined which DSP module it mapped to; effects are now identified purely by their table key (e.g. `[effect.chorus]`).

## Oscillators

One table per oscillator, keyed by name: `[oscillator.sub]`, `[oscillator.one]`, `[oscillator.two]`, `[oscillator.three]`.

| Field                   | Type    | Range       | Description                                                                                                                                                                                                                                                   |
|-------------------------|---------|-------------|---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| `wave_shape_index`      | integer | 0-13        | Waveform shape (see Waveforms table)                                                                                                                                                                                                                          |
| `course_tune`           | integer | -12 to +12  | Coarse pitch in semitones                                                                                                                                                                                                                                     |
| `fine_tune`             | integer | -63 to +63  | Fine pitch in cents                                                                                                                                                                                                                                           |
| `clipper_boost`         | integer | 0-30        | Clipper output boost in dB                                                                                                                                                                                                                                    |
| `shape_parameter1`      | number  | 0.0-1.0     | Wave Shape dependent. See the Waveforms table                                                                                                                                                                                                                 |
| `shape_parameter2`      | number  | 0.0-1.0     | Wave Shape dependent. See the Waveforms table                                                                                                                                                                                                                 |
| `shape_parameter3`      | number  | 0.0-1.0     | Wave Shape dependent. See the Waveforms table                                                                                                                                                                                                                 |
| `pitch_bend`            | integer | see below   | Pitch bend offset in cents (see [Pitch Bend](#pitch-bend))                                                                                                                                                                                                    |
| `portamento_enabled`    | boolean |             | Enable pitch glide between notes                                                                                                                                                                                                                              |
| `portamento_time`       | integer | 0-65535     | Glide duration in audio buffers                                                                                                                                                                                                                               |
| `hard_sync_enabled`     | boolean |             | Enable hard sync to master oscillator                                                                                                                                                                                                                         |
| `key_sync_enabled`      | boolean |             | Reset phase on each note                                                                                                                                                                                                                                      |
| `pitch_envelope_amount` | number  | -1.0 to 1.0 | How much the source routed to `OscPitchEG` (by default Envelope 1) modulates this oscillator's pitch                                                                                                                                                          |
| `vibrato_amount`        | number  | -1.0 to 1.0 | Vibrato depth for this oscillator. This is a [performance state field](#performance-state-fields): while playing, it is replaced by the source routed to `VibratoAmount` (by default the mod wheel). Leave at 0.0 and set `keyboard.mod_wheel_amount` instead |

### Example Oscillator

```toml
[oscillator.one]
fine_tune = 0
course_tune = 0
pitch_bend = 0
shape_parameter1 = 0.0
shape_parameter2 = 0.0
shape_parameter3 = 0.0
wave_shape_index = 3
key_sync_enabled = false
hard_sync_enabled = false
portamento_enabled = false
portamento_time = 7
clipper_boost = 0
pitch_envelope_amount = 0.0
vibrato_amount = 0.0
```

## Filter

Single filter table controlling the resonant lowpass filter.

| Field                      | Type    | Range     | Description                                                                                                                                            |
|----------------------------|---------|-----------|--------------------------------------------------------------------------------------------------------------------------------------------------------|
| `cutoff_frequency`         | number  | 20-16,800 | Filter cutoff in Hz                                                                                                                                    |
| `filter_poles`             | integer | 1-4       | Number of filter poles (1 = 6 dB/oct, 2 = 12, 3 = 18, 4 = 24)                                                                                          |
| `resonance`                | number  | 0.0-0.90  | Filter resonance (peak at cutoff)                                                                                                                      |
| `key_tracking_amount`      | number  | 0.0-1.0   | Bipolar key tracking (see [Key Tracking](#key-tracking))                                                                                               |
| `cutoff_modulation_amount` | number  | 0.0-1.0   | How strongly the source routed to `FilterCutoff` (by default LFO 1) moves the cutoff. 0.0 = no effect; 0.5 moves it by up to half the cutoff frequency |

### Example Filter

```toml
[filter]
cutoff_frequency = 16800
resonance = 0
filter_poles = 4
key_tracking_amount = 0.5
cutoff_modulation_amount = 0.0
```

## Envelopes

One table per envelope, keyed by name: `[envelope.amp]`, `[envelope.filter]`, `[envelope.envelope1]`, `[envelope.envelope2]`.

Each envelope is an ADSR (Attack, Decay, Sustain, Release) generator.

`amp` and `filter` are the dedicated amplifier and filter envelopes. `envelope1` and `envelope2` are freely assignable modulation sources; by default `envelope1` is routed to oscillator pitch (`OscPitchEG`), where each oscillator's `pitch_envelope_amount` controls how much it is affected. `envelope2` is not routed anywhere by default. The `amount`, `is_inverted` and `legato_is_enabled` fields apply to every envelope, including when it drives pitch.

| Field               | Type    | Range    | Description                                                                                                          |
|---------------------|---------|----------|----------------------------------------------------------------------------------------------------------------------|
| `amount`            | number  | 0.0-1.0  | Modulation depth (envelope intensity)                                                                                |
| `attack_ms`         | integer | 1-5000   | Attack time in milliseconds                                                                                          |
| `decay_ms`          | integer | 10-5000  | Decay time in milliseconds                                                                                           |
| `sustain_level`     | number  | 0.0-1.0  | Sustain level after decay                                                                                            |
| `release_ms`        | integer | 10-10000 | Release time in milliseconds                                                                                         |
| `is_inverted`       | boolean |          | Invert the envelope output                                                                                           |
| `legato_is_enabled` | boolean |          | Legato mode: a note played while the envelope is already running does not retrigger it. Defaults to false if omitted |
| `sustain_pedal`     | boolean |          | [Performance state](#performance-state-fields) — leave as false                                                      |

### Example Envelope

```toml
[envelope.amp]
attack_ms = 200
decay_ms = 200
release_ms = 200
sustain_level = 0.8
amount = 1.0
sustain_pedal = false
is_inverted = false
legato_is_enabled = false
```

## LFOs

One table per LFO, keyed by name: `[lfo.vibrato]`, `[lfo.lfo1]`, `[lfo.lfo2]`.

Low-frequency oscillators provide modulation sources for other parameters. `vibrato` is the dedicated vibrato (pitch modulation) LFO. `lfo1` and `lfo2` are freely assignable; by default `lfo1` modulates the filter cutoff. An LFO always produces its full swing — the destination decides how much of it to use (for example `filter.cutoff_modulation_amount` for the cutoff). The factory patches use these fixed values: `vibrato` has `center_value = 1.0` and `range = 1.0`, `lfo1` has `center_value = 0.0` and `range = 2.0`, and `lfo2` has `center_value = 0.5` and `range = 1.0`.

| Field                 | Type    | Range        | Description                                                                                                                                                              |
|-----------------------|---------|--------------|--------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| `wave_shape`          | integer | 0-13         | Waveform shape (see Waveforms table)                                                                                                                                     |
| `frequency`           | number  | 0.01-20000.0 | Oscillation frequency in Hz (used when `clock_synced` is false)                                                                                                          |
| `center_value`        | number  | -1.0 to 1.0  | Center point of modulation range                                                                                                                                         |
| `range`               | number  | 0.01-2.0     | Modulation depth (values near 0.01 are effectively no modulation)                                                                                                        |
| `phase`               | number  | 0.0-1.0      | Starting phase (0.0 to 1.0 wraps one cycle)                                                                                                                              |
| `clock_synced`        | boolean |              | When true, rate is determined by `thirty_second_notes` instead of `frequency`                                                                                            |
| `thirty_second_notes` | integer | 1–128        | Rate in 32nd note subdivisions when `clock_synced` is true (e.g. 32 = one note per bar in 4/4)                                                                           |
| `key_synced`          | boolean |              | When true, LFO phase resets on MIDI note-on. If `clock_synced` is also true, the reset waits for the next 32nd-note trigger after the key press so the LFO stays on beat |
| `synced_frequency`    | number  |              | [Performance state](#performance-state-fields) — computed at runtime from the active clock's BPM and `thirty_second_notes`; leave as 0.5                                 |

### Example LFO

```toml
[lfo.vibrato]
frequency = 5
synced_frequency = 0.5
thirty_second_notes = 32
clock_synced = false
key_synced = false
center_value = 1
range = 1
phase = 0
wave_shape = 0
```

## Modulation Matrix

`[mod_matrix.routes]` connects modulation sources to destinations. Each destination has at most one source. A destination that is missing from the table, or set to `"None"`, has no source.

```toml
[mod_matrix.routes]
Amplifier = "AmpEnvelope"
FilterCutoffEG = "FilterEnvelope"
FilterCutoff = "Lfo1"
Vibrato = "VibratoLfo"
VibratoAmount = "ModWheel"
OscPitchEG = "Envelope1"
OscClipperBoost = "Aftertouch"
OscShapeSpecific = "Lfo2"
SampleAndHoldInput = "Lfo2"
SampleAndHoldClock = "Noise"
```

The example above is the default set of routes and is what `init.toml` uses. The four `QuadMixerInput*` destinations and `PortamentoTime` have no default source, so they are left out; add for example `QuadMixerInputOne = "Lfo1"` to modulate oscillator one's level, or `PortamentoTime = "Aftertouch"` to modulate the pitch glide time.

The `[mod_matrix]` table itself also holds `sandh_speed`, the Sample and Hold **Noise Clock Speed** (normalized 0.0–1.0, shipped patches use `0.5`). It only has an effect when the `SampleAndHoldClock` source is `"Noise"`.

```toml
[mod_matrix]
sandh_speed = 0.5
```

### Destinations

| Destination           | What it controls                                                                                                                                    |
|-----------------------|-----------------------------------------------------------------------------------------------------------------------------------------------------|
| `Amplifier`           | The output amplifier level. Fixed in the UI to `AmpEnvelope`                                                                                        |
| `FilterCutoffEG`      | The filter cutoff envelope. Fixed in the UI to `FilterEnvelope`                                                                                     |
| `FilterCutoff`        | Cutoff modulation, layered on top of the cutoff envelope and scaled by `filter.cutoff_modulation_amount`                                            |
| `Vibrato`             | Oscillator pitch modulation Fixed in the UI to `VibratoLfo`                                                                                         |
| `VibratoAmount`       | How much of the `Vibrato` source is applied to oscillator pitch                                                                                     |
| `OscPitchEG`          | The oscillator pitch envelope, scaled per oscillator by `pitch_envelope_amount`                                                                     |
| `OscClipperBoost`     | Extra oscillator clipper boost on top of `clipper_boost`                                                                                            |
| `OscShapeSpecific`    | Wave shape specific modulation, used by Triangle, Saw, Ramp, Phase Distortion Even and Odd (scaled by `shape_parameter1`), Pulse, PM and Broken (scaled by `shape_parameter2`), Supersaw, AM and FM (scaled by `shape_parameter3`); other shapes ignore it |
| `SampleAndHoldInput`  | The source whose value the Sample and Hold samples                                                                                                  |
| `SampleAndHoldClock`  | The source that triggers each sample. `Noise` uses its own speed (`sandh_speed`); other sources trigger on the leading edge of their wave           |
| `QuadMixerInputSub`   | Modulates the sub oscillator's mixer level. It is effectively a per oscillator tremolo or secondary amp envelope control .                          |
| `QuadMixerInputOne`   | The same, for oscillator `one`                                                                                                                      |
| `QuadMixerInputTwo`   | The same, for oscillator `two`                                                                                                                      |
| `QuadMixerInputThree` | The same, for oscillator `three`                                                                                                                    |
| `PortamentoTime`      | Portamento glide time multiplied by `1 + source value` (positive lengthens, negative shortens), sampled at glide start; in-flight glides unaffected |

### Sources

| Source           | Description                                           |
|------------------|-------------------------------------------------------|
| `None`           | No source                                             |
| `Velocity`       | MIDI note velocity                                    |
| `ModWheel`       | Mod wheel, starting at `keyboard.mod_wheel_amount`    |
| `Aftertouch`     | Channel aftertouch, starting at `keyboard.aftertouch_amount` |
| `VibratoLfo`     | The dedicated vibrato LFO (`[lfo.vibrato]`)           |
| `Lfo1`           | Assignable LFO 1 (`[lfo.lfo1]`)                       |
| `Lfo2`           | Assignable LFO 2 (`[lfo.lfo2]`)                       |
| `AmpEnvelope`    | The amplifier envelope (`[envelope.amp]`)             |
| `FilterEnvelope` | The filter envelope (`[envelope.filter]`)             |
| `Envelope1`      | Assignable envelope 1 (`[envelope.envelope1]`)        |
| `Envelope2`      | Assignable envelope 2 (`[envelope.envelope2]`)        |
| `SampleAndHold`  | The Sample and Hold output: random with a `Noise` clock, stepped with other clocks |
| `Noise`          | White noise                                           |

Source and destination names are case sensitive.

## Mixer

`[mixer.output]` controls the master output, and one `[mixer.oscillator.<name>]` table per oscillator (`sub`, `one`, `two`, `three`) controls that oscillator's contribution to the mix.

| Field                  | Type    | Range       | Description                     |
|------------------------|---------|-------------|----------------------------------|
| `level`                | number  | 0.0-1.0     | Master output level             |
| `balance`              | number  | -1.0 to 1.0 | Master stereo pan (0 = center)  |
| `is_muted`             | boolean |             | Mute master output              |
| `soft_clip_is_enabled` | boolean |             | Enable the output soft clipping |

Each `[mixer.oscillator.<name>]` table has:

| Field      | Type    | Range       | Description                        |
|------------|---------|-------------|-------------------------------------|
| `level`    | number  | 0.0-1.0     | Oscillator output level            |
| `balance`  | number  | -1.0 to 1.0 | Oscillator stereo pan (0 = center) |
| `is_muted` | boolean |             | Mute this oscillator               |

### Example Mixer

```toml
[mixer.output]
level = 0.8
balance = 0
is_muted = false
soft_clip_is_enabled = true

[mixer.oscillator.sub]
level = 0
balance = 0
is_muted = false

[mixer.oscillator.one]
level = 1
balance = 0
is_muted = false

[mixer.oscillator.two]
level = 1
balance = 0
is_muted = false

[mixer.oscillator.three]
level = 1
balance = 0
is_muted = false
```

## Keyboard

Single keyboard table controlling MIDI response and velocity sensitivity.

| Field               | Type    | Range   | Description                                                     |
|---------------------|---------|---------|-------------------------------------------------------------------|
| `pitch_bend_range`  | integer | 2-12    | Maximum pitch bend in semitones                                 |
| `velocity_curve`    | number  | 0.0-1.0 | Velocity response curve (see [Velocity Curve](#velocity-curve)) |
| `aftertouch_amount` | number  | 0.0-1.0 | Starting value of the Aftertouch modulation source              |
| `mod_wheel_amount`  | number  | 0.0-1.0 | Starting value of the Mod Wheel modulation source               |
| `polarity_flipped`  | boolean |         | Invert polarity of all pitch-related inputs                     |

`aftertouch_amount` and `mod_wheel_amount` are the values the Aftertouch and Mod Wheel sources hold when the patch loads. With the default routes, `mod_wheel_amount` sets the vibrato depth and `aftertouch_amount` the oscillator clipper boost, until you move the wheel or press the keys (which overwrite them). They are [performance state fields](#performance-state-fields).

### Example Keyboard

```toml
[keyboard]
mod_wheel_amount = 0
aftertouch_amount = 0
velocity_curve = 0.5
polarity_flipped = false
pitch_bend_range = 12
```

## Effects

One table per effect, keyed by name: `[effect.<name>]`. There are 15 effects in total. Each has:

| Field        | Type       | Range   | Description                                                            |
|--------------|------------|---------|--------------------------------------------------------------------------|
| `is_enabled` | boolean    |         | Enable/disable the effect                                              |
| `parameters` | array of 4 | 0.0-1.0 | Effect-specific parameters                                             |

The table key identifies the effect (there is no separate `name` field). Effects are processed in this fixed order, regardless of where each `[effect.*]` table appears in the file:

| Key          | Name              | Param 0                               | Param 1                | Param 2                                              | Param 3       |
|--------------|-------------------|---------------------------------------|------------------------|------------------------------------------------------|---------------|
| `saturation` | Saturation        | type                                  | drive amount           | post-saturation gain cut                             | unused        |
| `compressor` | Colour Compressor | threshold                             | ratio                  | makeup gain                                          | wet/dry blend |
| `wavefolder` | Wave Folder       | fold amount (positive samples)        | asymmetric mode toggle | fold amount (negative samples, asymmetric mode only) | unused        |
| `bitcrusher` | Bit Crusher       | sample rate reduction                 | bot depth reduction    | wet/dry blend                                        | unused        |
| `clipper`    | Clipper           | threshold                             | pre-clip boost         | post-clip makeup gain                                | notch toggle  |
| `gate`       | Gate Clipping     | threshold                             | pre-gate level cut     | post-gate makeup gain                                | notch toggle  |
| `rectifier`  | Wave Rectifier    | full wave mode toggle (0 = half wave) | wet/dry blend          | unused                                               | unused        |
| `chorus`     | Chorus            | Depth                                 | Rate                   | Feedback                                             | wet/dry blend |
| `flanger`    | Flanger           | Depth                                 | Rate                   | Feedback                                             | wet/dry blend |
| `phaser`     | Phaser            | Rate                                  | wet/dry blend          | unused                                               | unused        |
| `autopan`    | Auto-Pan          | rate                                  | width                  | wave shape                                           | unused        |
| `tremolo`    | Tremolo           | rate                                  | depth                  | wave shape                                           | unused        |
| `delay`      | Delay             | amount                                | time                   | feedback                                             | unused        |
| `reverb`     | Reverb            | amount                                | size                   | length                                               | unused        |
| `filter`     | Utility Filter    | Cutoff Frequency                      | Resonance Level        | Mode                                                 | unused        |

All parameters use the range 0.0 to 1.0, including "unused" fields which should be set to 0.
Toggle parameters are 0.0 for Off and > 0.0 values for on but 1.0 is the preferred On value.

#### Saturation Type Values:

While each type actually corresponds to a range of values these are the simplest ones if you are doing this by hand

| Type                     | Field Value |
|--------------------------|-------------|
| Analog Modeled           | 0           |
| Tube Like                | 0.2         |
| Diode Like Soft Clipping | 0.3         |
| OpAmp Like Soft Clipping | 0.5         |
| Wave Shaping             | 0.6         |
| Sine Shapper             | 0.8         |
| Polynomial               | 1           | 

#### Auto Pan and Tremolo Wave Shape Values

While each type actually corresponds to a range of values these are the simplest ones if you are doing this by hand

| Wave Shape | Value |
|------------|-------|
| Sine       | 0     |
| Triangle   | 0.1   |
| Square     | 0.2   |
| Saw        | 0.25  |
| Pulse      | 0.35  |
| Ramp       | 0.45  |
| Supersaw   | 0.5   |
| AM/RM      | 0.6   |
| FM         | 0.7   |
| PM         | 0.8   |
| Broken     | 0.9   |
| Noise      | 1     |


#### Utility Filter Modes

| Mode      | Value |
|-----------|-------|
| Low Pass  | 0     |
| HighPass  | 0.3   |
| Band Pass | 0.6   |
| Notch     | 1     |



### Example Effect

```toml
[effect.saturation]
is_enabled = false
parameters = [0.5, 0.5, 0.5, 0]
```

## Waveforms

Both oscillators and LFOs use the same waveform index table:

| Index | Name                  | Description                                                                      |
|-------|-----------------------|----------------------------------------------------------------------------------|
| 0     | Sine                  | Pure sinusoidal                                                                  |
| 1     | Triangle              | Triangular wave (`shape_parameter1` shape modulation amount)                     |
| 2     | Square                | 50% duty cycle square                                                            |
| 3     | Saw                   | Rising sawtooth (`shape_parameter1` PWM amount)                                  |
| 4     | Pulse                 | Pulse with duty cycle (`shape_parameter1`) and PWM amount (`shape_parameter2`)   |
| 5     | Ramp                  | Falling sawtooth ramp (`shape_parameter1` PWM amount)                            |
| 6     | Supersaw              | Detuned sawtooth stack (`shape_parameter1` detune, `shape_parameter2` voice blend, `shape_parameter3` voice blend modulation) |
| 7     | AM                    | Amplitude modulation (`shape_parameter1` amount, `shape_parameter2` ring mod amount, `shape_parameter3` modulator modulation) |
| 8     | FM                    | Frequency modulation (`shape_parameter1` amount, `shape_parameter2` ratio, `shape_parameter3` modulator modulation) |
| 9     | PM                    | Phase modulation (`shape_parameter1` amount, `shape_parameter2` modulation amount) |
| 10    | Broken                | Deliberately glitchy/unstable oscillator (`shape_parameter1` jank amount, `shape_parameter2` broken modulation amount) |
| 11    | Phase Distortion Even | Phase distortion synthesis with Even harmonics* (`shape_parameter1` shape modulation amount) |
| 12    | Phase Distortion Odd  | Phase distortion synthesis with Odd harmonics* (`shape_parameter1` shape modulation amount)  |
| 13    | Noise                 | White noise                                                                      |

*No not that kind of Phase Distortion. This is my own take on phase distortion and isn't intended to emulate a CZ or anything else. It is smooth
yes full of harmonics.

## Notes for Manual Patch Editing

### Performance State Fields

Some fields reflect live performance state — they are updated in real time by MIDI input or the synth engine during playback. While you can set these in a patch file, they will be overwritten as soon as the corresponding MIDI event occurs. In most cases they should be left at their default values.

- `oscillator.<name>.pitch_bend` — Leave at 0 (overwritten by MIDI pitch bend wheel)
- `envelope.<name>.sustain_pedal` — Leave as false (overwritten by MIDI sustain pedal)
- `keyboard.mod_wheel_amount` and `keyboard.aftertouch_amount` — The starting value of the source; overwritten by the first mod wheel or aftertouch message
- `oscillator.<name>.vibrato_amount` — Leave at 0.0 (replaced while playing by the source routed to `VibratoAmount`)
- `lfo.<name>.synced_frequency` — Leave at 0.5 (computed at runtime from the active clock's BPM and `thirty_second_notes`)

### Key Tracking

`key_tracking_amount` is stored as a normalized 0.0–1.0 value but represents a bipolar range internally:

| Value | Effective tracking   | Meaning                                                  |
|-------|----------------------|-----------------------------------------------------------|
| 0.0   | -1.0 (full negative) | Higher notes lower the cutoff                            |
| 0.5   | 0.0 (no tracking)    | Cutoff is independent of pitch — **this is the default** |
| 1.0   | +1.0 (full positive) | Higher notes raise the cutoff                            |

The conversion is: `bipolar = (key_tracking_amount - 0.5) * 2.0`. The reference note is MIDI note 64 (E4) — notes above shift the cutoff up or down relative to that center depending on the tracking direction.

### Pitch Bend

`pitch_bend` is stored in **cents** (100 cents = 1 semitone), not raw MIDI values. Its effective range is determined by the `keyboard.pitch_bend_range` setting:

- Maximum positive bend = `pitch_bend_range × 100` cents
- Maximum negative bend = `-(pitch_bend_range × 100)` cents

For example, with `pitch_bend_range: 12` (12 semitones = 1 octave), the range is -1200 to +1200 cents. With `pitch_bend_range: 2`, the range is -200 to +200 cents.

A value of 0 means no pitch bend (center position). This is a [performance state field](#performance-state-fields) — it will be overwritten by MIDI pitch bend input during playback.

### Velocity Curve

`velocity_curve` controls how MIDI velocity maps to amplitude. The value 0.5 is the midpoint:

| Value   | Response          | Behavior                                           |
|---------|-------------------|------------------------------------------------------|
| 0.0     | Fixed             | All velocities produce maximum volume              |
| 0.0–0.5 | Compressed        | Softer touch still produces relatively loud output |
| 0.5     | Linear            | Velocity maps 1:1 to amplitude                     |
| 0.5–1.0 | Expanded          | Requires harder touch for loud output              |
| 1.0     | Maximum expansion | Very sensitive to velocity differences             |

### Parameter Validation

TOML files are validated at runtime. Invalid values will be clamped to their ranges. However, it is best practice to respect the documented ranges when editing patches manually.

### File Format

- Use standard TOML formatting (valid TOML is required)
- All numeric values must be valid TOML numbers (not strings)
- Boolean values use TOML `true` and `false` (not strings)
- Arrays (such as an effect's `parameters`) may use a trailing comma; unlike JSON, TOML permits this

### Creating New Patches

Start from `init.toml` as a template and modify parameters as desired. The initial patch is a good reference for structure and default values.

## Example: Creating a Saw Lead

Here is a simplified example of a sawtooth lead patch with portamento:

```toml
[oscillator.sub]
fine_tune = 0
course_tune = -12
pitch_bend = 0
shape_parameter1 = 0
shape_parameter2 = 0
shape_parameter3 = 0
wave_shape_index = 3
key_sync_enabled = false
hard_sync_enabled = false
portamento_enabled = true
portamento_time = 27
clipper_boost = 0
pitch_envelope_amount = 0
vibrato_amount = 0

[oscillator.one]
fine_tune = 0
course_tune = 0
pitch_bend = 0
shape_parameter1 = 0
shape_parameter2 = 0
shape_parameter3 = 0
wave_shape_index = 3
key_sync_enabled = false
hard_sync_enabled = false
portamento_enabled = true
portamento_time = 27
clipper_boost = 0
pitch_envelope_amount = 0
vibrato_amount = 0

[oscillator.two]
fine_tune = 0
course_tune = 12
pitch_bend = 0
shape_parameter1 = 0
shape_parameter2 = 0
shape_parameter3 = 0
wave_shape_index = 3
key_sync_enabled = false
hard_sync_enabled = false
portamento_enabled = true
portamento_time = 27
clipper_boost = 0
pitch_envelope_amount = 0
vibrato_amount = 0

[oscillator.three]
fine_tune = 0
course_tune = 0
pitch_bend = 0
shape_parameter1 = 0
shape_parameter2 = 0
shape_parameter3 = 0
wave_shape_index = 0
key_sync_enabled = false
hard_sync_enabled = false
portamento_enabled = false
portamento_time = 7
clipper_boost = 0
pitch_envelope_amount = 0
vibrato_amount = 0

[filter]
cutoff_frequency = 8000
resonance = 0.5
filter_poles = 4
key_tracking_amount = 0.8
cutoff_modulation_amount = 0.25

[envelope.amp]
attack_ms = 50
decay_ms = 300
release_ms = 500
sustain_level = 0.7
amount = 1
sustain_pedal = false
is_inverted = false
legato_is_enabled = false

[envelope.filter]
attack_ms = 10
decay_ms = 200
release_ms = 300
sustain_level = 0.5
amount = 1
sustain_pedal = false
is_inverted = false
legato_is_enabled = false

[envelope.envelope1]
attack_ms = 1
decay_ms = 200
release_ms = 10
sustain_level = 0
amount = 1
sustain_pedal = false
is_inverted = false
legato_is_enabled = false

[envelope.envelope2]
attack_ms = 1
decay_ms = 121
release_ms = 10
sustain_level = 0
amount = 1
sustain_pedal = false
is_inverted = false
legato_is_enabled = false

[lfo.vibrato]
frequency = 5
synced_frequency = 0.5
thirty_second_notes = 32
clock_synced = false
key_synced = false
center_value = 1
range = 1
phase = 0
wave_shape = 0

[lfo.lfo1]
frequency = 0.1
synced_frequency = 0.5
thirty_second_notes = 32
clock_synced = false
key_synced = false
center_value = 0
range = 2
phase = 0
wave_shape = 0

[lfo.lfo2]
frequency = 0.1
synced_frequency = 0.5
thirty_second_notes = 32
clock_synced = false
key_synced = false
center_value = 0.5
range = 1
phase = 0
wave_shape = 0

[mod_matrix.routes]
Amplifier = "AmpEnvelope"
FilterCutoffEG = "FilterEnvelope"
FilterCutoff = "Lfo1"
Vibrato = "VibratoLfo"
VibratoAmount = "ModWheel"
OscPitchEG = "Envelope1"
OscClipperBoost = "Aftertouch"
OscShapeSpecific = "Lfo2"

[mixer.output]
level = 0.8
balance = 0
is_muted = false
soft_clip_is_enabled = true

[mixer.oscillator.sub]
level = 0.3
balance = -0.3
is_muted = false

[mixer.oscillator.one]
level = 1
balance = 0
is_muted = false

[mixer.oscillator.two]
level = 1
balance = 0.3
is_muted = false

[mixer.oscillator.three]
level = 0
balance = 0
is_muted = true

[keyboard]
mod_wheel_amount = 0
aftertouch_amount = 0
velocity_curve = 0.5
polarity_flipped = false
pitch_bend_range = 12

[effect.saturation]
is_enabled = false
parameters = [0, 0, 0, 0]

[effect.compressor]
is_enabled = false
parameters = [0, 0, 0, 0]

[effect.wavefolder]
is_enabled = false
parameters = [0, 0, 0, 0]

[effect.bitcrusher]
is_enabled = false
parameters = [0, 0, 0, 0]

[effect.clipper]
is_enabled = false
parameters = [0, 0, 0, 0]

[effect.gate]
is_enabled = false
parameters = [0, 0, 0, 0]

[effect.rectifier]
is_enabled = false
parameters = [0, 0, 0, 0]

[effect.chorus]
is_enabled = true
parameters = [1.0, 0.2, 0.0, 0.3]

[effect.flanger]
is_enabled = false
parameters = [0.5, 0.0633, 0.5, 0.5]

[effect.phaser]
is_enabled = false
parameters = [0.5, 0.0633, 0.5, 0.5]

[effect.autopan]
is_enabled = false
parameters = [0, 0, 0, 0]

[effect.tremolo]
is_enabled = false
parameters = [0, 0, 0, 0]

[effect.delay]
is_enabled = false
parameters = [0, 0, 0, 0]

[effect.reverb]
is_enabled = false
parameters = [0, 0, 0, 0]

[effect.filter]
is_enabled = false
parameters = [0, 0, 0, 0]
```
