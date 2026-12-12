# Controls

There are 4 sections to the UI. The Synth, Mod Matrix and Effects Tabs and the Settings Menu.

The main Synth tab contains all controls for the synth voices, the mixer, and the performance controls like Vibrato and Pitch Bend parameters. 

The Mod Matrix tab chooses which modulation source drives each modulation destination, and holds the freely assignable LFOs and envelopes. See [Mod Matrix Tab](#mod-matrix-tab).


The Effects tab contains all the effects modules and sit in the over all signal chain between everything in the Synth panel, with the exception of 
the output mixer, and the final audio output. The effects are laid out in order of signal flow starting from the top left and proceeding effect to 
effect. The last effect in a row then goes to the first (left most) effect in the next row down.


The Settings Menu has its own page [here](./settings-menu.md)

Most controls should reset to the defaults for the patch you selected, or the init patch if you haven't, when you double click them.

---

## Synth Tab

### Oscillators

AccSyn has four oscillators: **Sub Oscillator**, **Oscillator 1**, **Oscillator 2**, and **Oscillator 3**. They are identical except that the sub 
oscillator is pitched 1 octave below the played note. 

| Control                     | Description                                                                                                                |
|-----------------------------|----------------------------------------------------------------------------------------------------------------------------|
| **Wave Shape**              | Selects the waveform. See the [Wave Shapes](#wave-shapes) section below.                                                   |
| **Coarse Tune**             | Pitch offset in semitones (−12 to +12).                                                                                    |
| **Fine Tune**               | Pitch offset in cents (−63 to +63).                                                                                        |
| **Boost**                   | Per Osillator Clipper input boost (0–30db). Adds harmonic content and dirt before the signal reaches the mixer.            |
| **Pitch Modulation Amount** | How much the source routed to **Oscillator Pitch Mod** (by default Envelope 1) moves this oscillator's pitch. +/- 1 octave |
| **Shape Parameter 1**       | Waveform dependent.See the [Wave Shapes](#wave-shapes) section below.                                                      |
| **Shape Parameter 2**       | Waveform dependent. See the [Wave Shapes](#wave-shapes) section below.                                                     |
| **Shape Parameter 3**       | Waveform dependent. See the [Wave Shapes](#wave-shapes) section below.                                                     |

The Oscillator boost is integral to the Oscillator and is totally separate from the Effects section Clipper.

#### Wave Shapes

| Index | Name                  | Shape Parameter 1 | Shape Parameter 2 | Shape Parameter 3    | Notes                                           |
|-------|-----------------------|-------------------|-------------------|----------------------|-------------------------------------------------|
| 0     | Sine                  | N/A               | N/A               | N/A                  |                                                 |
| 1     | Triangle              | Shape Modulation  | N/A               | N/A                  |                                                 |
| 2     | Square                | N/A               | N/A               | N/A                  |                                                 |
| 3     | Saw                   | PWM Amount        | N/A               | N/A                  | Rising sawtooth wave                            |
| 4     | Pulse                 | Pulse Width       | PWM Amount        | N/A                  | Width adjustable pulse                          |
| 5     | Ramp                  | PWM Amount        | N/A               | N/A                  | Falling sawtooth wave                           |
| 6     | Supersaw              | Detune            | Voice Blend       | Voice Blend Modulation | 7 detuned Sawtooth waves                        |
| 7     | AM/RM                 | Amount            | Ring Mod Amount   | Modulator Modulation | Morph between AM & Ring Mod                     |
| 8     | FM                    | Amount            | Ratio             | Modulator Modulation | Bare Bones 2 Op FM                              |
| 9     | PM                    | Amount            | Modulation Amount | N/A                  | Phase Modulation                                |
| 10    | Broken                | How Broken?       | Broken Modulation Amount? | N/A                  | Sort of self explanitory                        |
| 11    | Phase Distortion Even | Shape Modulation  | N/A               | N/A                  | Phase Distoriton synthesis with even harmonics* |
| 12    | Phase Distortion Odd  | Shape Modulation  | N/A               | N/A                  | Phase Distoriton synthesis with odd harmonics*  |
| 13    | Noise                 | N/A               | N/A               | N/A                  | N/A                                             |

*No not that kind of Phase Distortion. This is my own take on phase distortion and isn't intended to emulate a CZ or anything else. It is smooth
yes full of harmonics.

#### Wave Shape Specific Modulation

The **Wave Shape Specific Modulation** destination on the [Mod Matrix tab](#mod-matrix-tab) is sent to all the oscillators. The effect it has, as 
the name suggests, is wave shape dependent. The following wave shapes currently make use of it.

| Shape    | What the modulation source does                                   | Amount Control Parameter                       |
|----------|-------------------------------------------------------------------|------------------------------------------------|
| Triangle | Scales the height of the wave: positive values raise it and negative values lower it. With the oscillator **Boost** clipper engaged, the raised peaks are clipped, flattening the wave towards a trapezoid. | **Shape Modulation** (Shape Parameter 1) |
| Saw      | Varies the duty cycle of the wave, a PWM-like effect.             | **PWM Amount** (Shape Parameter 1)             |
| Ramp     | Varies the duty cycle of the wave, a PWM-like effect.             | **PWM Amount** (Shape Parameter 1)             |
| Pulse    | Pulse width modulation (PWM).                                     | **PWM Amount** (Shape Parameter 2)             |
| Supersaw | Modulates the blend of the detuned voices around **Voice Blend**. | **Voice Blend Modulation** (Shape Parameter 3) |
| AM/RM    | Modulates the **Ring Mod Amount**, morphing between AM and ring modulation. | **Modulator Modulation** (Shape Parameter 3)   |
| FM       | Modulates the depth of the frequency modulation.                  | **Modulator Modulation** (Shape Parameter 3)   |
| PM       | Modulates the depth of the phase modulation around **Amount**.    | **Modulation Amount** (Shape Parameter 2)      |
| Broken   | Modulates how broken the wave is around **How Broken?**.          | **Broken Modulation Amount?** (Shape Parameter 2) |
| Phase Distortion Even | Modulates the depth of the phase distortion, changing the harmonic content. | **Shape Modulation** (Shape Parameter 1) |
| Phase Distortion Odd  | Modulates the depth of the phase distortion, changing the harmonic content. | **Shape Modulation** (Shape Parameter 1) |

---

### Filter

A resonant lowpass filter placed after the oscillator mix.

| Control          | Description                                           |
|------------------|-------------------------------------------------------|
| **Cutoff**       | Filter cutoff frequency in Hz.                        |
| **Resonance**    | Resonance (peak) at the cutoff frequency.             |
| **Poles**        | Filter slope: 1–4 poles (6, 12, 18, or 24 dB/octave). |
| **Key Tracking** | Positive and negative key tracking. See note.         |
| **EG Amount**    | How much the Filter Envelope modulates the cutoff.    |
| **Mod Amount**   | How much the source routed to **Filter Cutoff** in the [Mod Matrix](#mod-matrix-tab) (by default LFO 1) modulates the cutoff. |

__Filter Key Tracking Note__ - The value is bipolar.  The key tracking centers around E4/MIDI note 64 which will always get the filter value you set with cutoff and then notes above or
below are altered as you change the key tracking. 
In the middle there is no tracking, To the right you get normal key tracking where the 
filter opens up as you play higher notes. To the left you get negative key tracking where the higher notes get darker and the lower notes get 
brighter.   

#### Filter Envelope

An ADSR envelope dedicated to filter cutoff modulation. An ADSR envelope to modulate the cutoff of the filter over time with the played note. 

In normal mode, the envelope modulation starts at the cutoff value you set and then goes up to the maximum and back down. Setting just decay with 
give you the standard filter envelope high to low effect on each note.

The inverted mode flips the envelope so that the filter starts at the cut off value that you set and goes down to the note fundamental frequency 
and back up. Setting just the decay gives you the standard filter envelope low to high effect on each note.

Due to the interaction of the filter envelope sustain and the need for there to be somewhere for the cutoff to go I suggest starting with the 
cutoff in the center and tune by ear from there. 

| Control      | Description                                   |
|--------------|-----------------------------------------------|
| **Atk**      | Attack time in milliseconds.                  |
| **Dec**      | Decay time in milliseconds.                   |
| **Sus**      | Sustain level (0.0–1.0).                      |
| **Rel**      | Release time in milliseconds.                 |
| **Inverted** | Inverts the envelope shape                    |
| **Legato**   | Legato mode (see [Legato Mode](#legato-mode)) |

#### Legato Mode

Every envelope has its own **Legato** switch which is off by default. Normally each new note restarts the envelope from its attack stage. With Legato on however, a note played while the envelope is already running doesn't retrigger the envelope it just changes the note and keeps the current envelope cycle going. 

Each envelope is set independently, so you can, for example, keep the Amp envelope
retriggering while the Filter envelope plays legato.

#### Filter Cutoff Modulation

The filter modulation amount in the filter section attenuates the modulation source applied in the modulation matrix to the **Filter Cutoff** destination.
[Mod Matrix](#mod-matrix-tab) (LFO 1 by default)

This modulates the cutoff frequency around (above and below) the current frequency set by the cutoff slider, and layers on top of the Filter Envelope so using both can produce some interesting effects. 

---

### Amp Envelope

An ADSR envelope to modulate the amplitude of the played notes over time. The inverted mode flips the envelope so that the 
note starts at maximum amplitude and then the envelope lowers the amplitude and brings it back to full based on how you set it.

| Control      | Description                                                              |
|--------------|--------------------------------------------------------------------------|
| **Atk**      | Attack time in milliseconds.                                             |
| **Dec**      | Decay time in milliseconds.                                              |
| **Sus**      | Sustain level (0.0–1.0).                                                 |
| **Rel**      | Release time in milliseconds.                                            |
| **Inverted** | Inverts the envelope — amplitude starts at full and decreases on attack. |
| **Legato**   | Legato mode (see [Legato Mode](#legato-mode))                            |

---

### Pitch Modulation

Bi-polar pitch modulation around the played not frequency. The modulation destination  **Oscillator Pitch Mod** defaults to source Envelope 1 in the [Mod Matrix tab](#mod-matrix-tab). Each oscillator has a **Pitch Modulation Amount** control that determines how much it is affected by the applied modulation source. This work along side the vibrato pitch modulation.

By default this provides classic pitch envelope effects either up or down. You can however apply other sources such as the sample and hold. You can set the source as an LFO and while this is largely redundant, given the vibrato, they can combined in various ways so get creative.

---

### Mixer

Controls the level, stereo position, and mute state for each oscillator and for the master output.

#### Per-Oscillator (Sub, Osc 1, Osc 2, Osc 3)

| Control     | Description                                                  |
|-------------|--------------------------------------------------------------|
| **Level**   | Oscillator output level (0.0–1.0).                           |
| **Balance** | Stereo pan (left = −1.0, center = 0, right = 1.0).           |
| **Mute**    | Silences this oscillator without changing its level setting. |

#### Output

| Control     | Description                    |
|-------------|--------------------------------|
| **Level**   | Master output level (0.0–1.0). |
| **Balance** | Master stereo pan.             |
| **Mute**    | Silences all output.           |

---

### Oscillator Options

Global and per-oscillator performance settings.

| Control              | Description                                                                                                                                                         |
|----------------------|---------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| **Portamento**       | Enables pitch glide between notes. The UI controls all oscillators together; per-oscillator values can be set manually in patch files.                              |
| **Time**             | Portamento glide duration.                                                                                                                                          |
| **Hard Sync**        | Syncs oscillator 2's phase to oscillator 1, producing hard sync effect.                                                                                             |
| **Key Sync**         | Resets the oscillator phase on each note-on. Useful for consistent attack transients.                                                                               |
| **Pitch Bend Range** | Maximum pitch bend in semitones (2–12).                                                                                                                             |
| **Velocity Curve**   | Shapes how MIDI velocity maps to amplitude. 0.5 is linear; lower values compress dynamics; higher values expand them.                                               |
| **Polarity**         | Inverts the polarity of the output signal. Usually not audible on its own; useful when AccSyn is combined with another signal source and phase cancellation occurs. |
| **Sustain**          | Sustain pedal state (mirrors MIDI CC 64).                                                                                                                           |

---

### Vibrato

The Vibrato section controls a dedicated LFO. The MIDI mod wheel (`CC#1`) sets the depth of its effect on the oscillators: the Mod Wheel is the 
source routed to the `VibratoAmount` destination — the **Vibrato Amount** drop-down on the [Mod Matrix tab](#mod-matrix-tab); it can also be changed 
in the patch file (see [Patch Format](./patch-format.md#modulation-matrix)). The LFO that supplies the Vibrato waveform itself is edited in this 
section; its route into the matrix (`Vibrato`) is fixed to `VibratoLfo` in the UI.

With some exceptions noted in this table that LFO is applied to the pitch of the oscillator producing a Vibrato effect. Here is the effect it has 
on each oscillator.

| Waveshape | Target              | Effect Produced                                      | 
|-----------|---------------------|------------------------------------------------------|
| Sine      | Frequency           | Vibrato                                              |
| Triangle  | Frequency           | Vibrato                                              |
| Square    | Frequency           | Vibrato                                              |
| Ramp      | Frequency           | Vibrato                                              |
| Supersaw  | Frequency           | Vibrato                                              |
| AM/RM     | Modulator Frequency | Ghostly Overtone Vibrato                             |
| FM        | Modulator Frequency | Basic 3rd Operator. Modwheel -> Modulator -> Carrier |
| PM        | Frequency           | Pulsing effect that changes speed in time to the LFO |
| Broken    | Frequency           | Vibrato                                              |
| Noise     | N/A                 | N/A                                                  |


The Vibrato section has the following controls for the underlying Vibrato LFO

| Control        | Description                                                       |
|----------------|-------------------------------------------------------------------|
| **Frequency**  | The LFO's rate in Hz or clock divisions if clock synced           |
| **Wave Shape** | Wave shape for the LFO                                            |
| **Phase**      | Set the current phase of the LFO. Manually sync to other sounds   |
| **Clock Sync** | Syncs LFO rate to the clock (internal, or MIDI if selected)       |
| **Key Sync**   | Reset the LFO on each key press. Works with or without Clock Sync |


---

## Mod Matrix Tab

The Mod Matrix connects modulation **sources** to **destinations**. Each destination has a drop-down that picks the one source that drives it, 
and the five freely assignable sources (two LFOs, two envelopes, and the Sample and Hold) are edited on the same tab.

It is important to keep in mind the polarity and range of the modulation sources and destinations. Not that creating wild ranges that the source 
doesn't expect is a problem, it might sound great, but you might not get what you expect. The goal is not to stop you in some pre-determined 
musical "sweet spot" and let you experiment inappropriate values to create new sounds.  Manual modification of patch files can give you an even 
wider range of options. see [Patch Format](./patch-format.md#modulation-matrix).

### Sources

Sources can be continuous like LFOs, one shot like envelopes, or can be manually controlled at performance time like mod wheel, aftertouch,
or velocity.  If you don't get any sound or it doesn't seem like it is modulating check the source and destination for a mismatch.

Some sources can provide either uni-polar (0 to 1 or 0% to 100%) like an envelope or bi-polar (-1 to 1 or -100% to +100%) like an LFO. LFO 1 and LFO 2 have center value and range controls that let you fine tune this. For example the default is center 
value of 0 and range of 2. This means it swings from -1 to +1 around that 0 center point. To get a uni-polar lfo set the center value to 0.5 and 
the range to 1.  Or play with asymmetrical combination to get more interesting modulation.

### Destinations

Some of the destination expect uni-polar modulation and other bi-polar. If you send a bi-polar source to a uni-polar destination it will just 
saturate at 0 and you will get either silence or no modulation for the negative half of the swing. If you send a uni-polar source to a bi-polar 
destination you will just get what ever effect the positive half of the modulation would do. This can create some interesting sounds or unusable 
noise so experiment with it and see what works.

Some destinations aren't ends in them selves. Vibrato being a prime example. There is a Vibrato LFO you can control on the Synthemsizer tab and 
the Modulation Destination on the Mod Matrix tab just controls the amount of the Vibrato not the speed etc. But the 2 interact so play with 
different combination of mod source and configuration of each source..



### Matrix

| Destination                        | What it controls                                                                                                                                                                                | Default source |
|------------------------------------|-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|----------------|
| **Vibrato Amount**                 | The amount our depth of modultion fpr the [Vibrato](#vibrato) LFO.                                                                                                                              | Mod Wheel      |
| **Filter Cutoff**                  | Cutoff modulation layered on top of the Filter Envelope, scaled by the Filter **Mod Amount**.                                                                                                   | LFO 1          |
| **Oscillator Pitch Mod**           | Oscillator pitch modulation, scaled per oscillator by **Pitch Modulation Amount**.                                                                                                              | Envelope 1     |
| **Oscillator Clipper Boost**       | Extra boost into each oscillator's clipper, on top of the **Boost** control.                                                                                                                    | Aftertouch     |
| **Wave Shape Specific Modulation** | Modulation that each oscillator's wave shape uses in its own way: for example PWM for Pulse, Saw and Ramp. See [Wave Shape Specific Modulation](#wave-shape-specific-modulation). | LFO 2          |
| **Portamento Time**                | Modulates the portamento time parameter. It modulates around the time set in the Synth tab so bipolar modulation sources will increase and decrease the time.                                   | None           |
| **Sample and Hold Input**          | The modulation source that will be sampled to set the output modulation value                                                                                                                   | LFO 2          |
| **Sample and Hold Clock**          | The clock source to trigger sampling the input. Noise has its own speed control. Others sample on the leading edge of their wave form.                                                          | Noise          |
| **Sub Oscillator Level**           | Modulates the Sub Oscillator's level in the mixer, on top of its mixer **Level**. With no source the level is unchanged.                                                                        | None           |
| **Oscillator 1 Level**             | As above, for Oscillator 1.                                                                                                                                                                     | None           |
| **Oscillator 2 Level**             | As above, for Oscillator 2.                                                                                                                                                                     | None           |
| **Oscillator 3 Level**             | As above, for Oscillator 3.                                                                                                                                                                     | None           |

The Oscillator Level destinations multiply the oscillator's level by the source value, so a uni-polar source such as an envelope or LFO set to
a 0 to 1 range fades the oscillator in and out. A bi-polar source swings the level negative, which inverts the oscillator's polarity.

The Portamento Time destination samples its source when a glide starts (note-on or pitch-bend retarget), so changing the source value does not 
affect a glide already under way — the new value applies from the next glide. With no source the glide time is unchanged, and the destination only 
has an effect while **Portamento** is enabled.

The amplifier and filter envelopes, and the vibrato lfo, are handled as part of the matrix internally but with fixed sources in the UI.
They can be changed in the patch file, see [Patch Format](./patch-format.md#modulation-matrix).

Available sources:

| Source              | Description                                                                       |
|---------------------|-----------------------------------------------------------------------------------|
| **None**            | No source.                                                                        |
| **Velocity**        | MIDI note velocity.                                                               |
| **Mod Wheel**       | The MIDI mod wheel (`CC#1`).                                                      |
| **Aftertouch**      | MIDI channel aftertouch.                                                          |
| **Vibrato LFO**     | The dedicated Vibrato LFO from the Synth tab.                                     |
| **LFO 1**           | Assignable LFO 1.                                                                 |
| **LFO 2**           | Assignable LFO 2.                                                                 |
| **Amp Envelope**    | The Amp Envelope from the Synth tab.                                              |
| **Filter Envelope** | The Filter Envelope from the Synth tab.                                           |
| **Envelope 1**      | Assignable Envelope 1 (the Synth tab Pitch Envelope).                             |
| **Envelope 2**      | Assignable Envelope 2.                                                            |
| **Sample and Hold** | Provides Random (noise clock) or cyclical (other clock sources) modulation values |
| **Noise**           | Random White Noise                                                                |
Most destinations' sources can also be changed over MIDI. The Oscillator Level and Portamento Time destinations have no CC, so set their sources in the Mod Matrix tab or in the patch file. See [MIDI Implementation](./midi-implementation.md).

### Modulation Sources

#### LFO 1 and LFO 2

| Control        | Description                                                                                                                                  |
|----------------|----------------------------------------------------------------------------------------------------------------------------------------------|
| **Frequency**  | LFO rate in Hz (or in beat intervals when Clock Sync is enabled).                                                                            |
| **Wave Shape** | LFO waveform (same options as oscillators).                                                                                                  |
| **Phase**      | Adjust the phase of the LFO in real time (0 to 360 degrees).                                                                                 |
| **Reset**      | Resets the LFO phase.                                                                                                                        |
| **Clock Sync** | Syncs the LFO rate to the active clock: the internal clock, or incoming MIDI clock if enabled in Settings. See [Clock Settings](./settings-menu.md#clock-settings). |
| **Key Sync**   | Restarts the LFO on each MIDI note on event. Can be combined with Clock Sync.                                                                |
| **Center**     | The value the LFO swings around. Shifts the whole output up or down (−1.0 to 1.0).                                                           |
| **Range**      | The peak to peak size of the swing, so the output is the center plus or minus half the range. Near 0 means almost no modulation (up to 2.0). |

#### Envelope 1 and Envelope 2

| Control      | Description                   |
|--------------|-------------------------------|
| **Atk**      | Attack time in milliseconds.  |
| **Dec**      | Decay time in milliseconds.   |
| **Sus**      | Sustain level (0.0–1.0).      |
| **Rel**      | Release time in milliseconds. |
| **Inverted** | Inverts the envelope shape.   |
| **Legato**   | Legato mode (see [Legato Mode](#legato-mode)) |

#### Sample and Hold

| Control               | Description                                                                     |
|-----------------------|---------------------------------------------------------------------------------|
| **Noise Clock Speed** | This attenuates the noise clocks trigger rate to bringing into an audible range |

---

## Effects Tab

All effects are applied in series after the synthesizer signal chain. Each has an **Enable** toggle. Disabled effects pass audio through unchanged.

### 1 — Saturation

Adds harmonic distortion. 

| Control                      | Description                                                    |
|------------------------------|----------------------------------------------------------------|
| **Type**                     | Saturation algorithm.                                          |
| **Amount**                   | Drive amount.                                                  |
| **Post Saturation Gain Cut** | Level trim after saturation to compensate for volume increase. |


Saturation Types:

| Type                     | Description                                                                                 |
|--------------------------|---------------------------------------------------------------------------------------------|
| Analog Modeled           | Emulates saturation from analog devices                                                     |
| Tube Like                | Emulates saturation from tubes                                                              |
| Diode Like Soft Clipping | Cubic soft clipping. Softer than hard clipping but softer than the OpAmp soft clipping      |
| OpAmp Like Soft Clipping | Tanh soft clipping. A gentler soft clipping but less transparent at lower levels than cubic |
| Wave Shaping             | Adjust the odd harmonics giving the wave a rounder but steeper shape                        |
| Sine Shapper             | Rounds out the wave form to make it more sine like                                          |
| Polynomial               | Chebyshev Polynomial Wave Shaping                                                           | 



### 2 — Colour Compressor

A really basic compressor with instant linear attack and release. More an effect to add colour and harmonics more than for subtle transient control.

| Control         | Description                                          |
|-----------------|------------------------------------------------------|
| **Threshold**   | Level above which compression is applied.            |
| **Ratio**       | Compression ratio.                                   |
| **Makeup Gain** | Add back level lost due to compression               |
| **Blend**       | Wet/Dry signal blend (Left: 0% Wet, Right: 100% Wet) |

### 3 — Wave Folder

Folds the waveform back on itself, adding upper harmonics. Think of it like a clipper but instead of holding the level at the threshold, values 
above the threshold are mirrored back down below it.

Normal mode applies the threshold to both positive and negative sample values. Asymmetrical mode allows you to fold the positive and negative 
samples by different amounts. 

| Control                  | Description                                                           |
|--------------------------|-----------------------------------------------------------------------|
| **Fold Amount**          | Folding depth applied to positive samples.                            |
| **Asymmetrical**         | When enabled, positive and negative samples are folded independently. |
| **Negative Fold Amount** | Folding depth for negative samples (active in Asymmetrical mode).     |

### 4 — Bit Crusher

A sample rate and/or bit depth reduction effect for lo-fi aliasing and quantization noise. 
Sample rate reduction is relative to the current sample rate so at 48KHz 10x reduction is equivalent to 4.8KHz but at 96KHz 10x reduction is equivalent to 9.6Khz.

| Control                   | Description                                                                      |
|---------------------------|----------------------------------------------------------------------------------|
| **Sample Rate Reduction** | Amount of reduction of the current sample rate. (Left: 0x, Right: 10x reduction) |
| **Bit Depth Reduction**   | Amount of bit depth reduction. (Left: 12bit, Right: 1bit)                        |
| **Blend**                 | Wet/Dry signal blend (Left: 0% Wet, Right: 100% Wet)                             | 

### 5 — Clipper

Applies basic hard clipping to the signal, think fuzz pedal. The normal mode clips signal above the threshold level down to the threshold.  Notch 
mode sets signal above the threshold level to 0 creating a much more aggressive distortion.

| Control                   | Description                                                                    |
|---------------------------|--------------------------------------------------------------------------------|
| **Threshold**             | Clip threshold.                                                                |
| **Pre-Clip Boost**        | Gain added before clipping to push more of the signal into threshold.          |
| **Post-Clip Makeup Gain** | Add back level lost due to clipping.                                           |
| **Notch**                 | Clips the value to 0 rather than to the threshold for more extreme distortion. |

### 6 — Gate Clipping

This is an inverted `Clipper`. It Hard clips the signal below a minimum threshold level rather than above. The normal mode clips signal below the threshold level up to the threshold, mirroring the `Clipper` functionality.  Notch mode sets signal below the threshold level to 0 creating a much more aggressive distortion.

| Control                   | Description                                                                    |
|---------------------------|--------------------------------------------------------------------------------|
| **Threshold**             | Level below which the gate closes.                                             |
| **Pre-Gate Cut**          | Attenuates signal before the gate to increase the amount of clipping.          |
| **Post-Gate Makeup Gain** | Add back level lost due to clipping.                                           |
| **Notch**                 | Clips the value to 0 rather than to the threshold for more extreme distortion. |

### 7 — Wave Rectifier

Flips or removes negative samples, changing the waveform symmetry and adding harmonics. 
Full Wave effectively doubles the frequency of the signal. The effect varies depending on the harmonics already in the signal. For more complex signals it creates a sort of octave fuzz type sound. It also produces different results when stacked with other effects.

| Control                   | Description                                                           |
|---------------------------|-----------------------------------------------------------------------|
| **Half Wave / Full Wave** | Half Wave removes negative samples; Full Wave flips them to positive. |
| **Blend**                 | Wet/Dry signal blend (Left: 0% Wet, Right: 100% Wet)                  |

### 8 — Chorus

3 voice chorus effect

| Control      | Description                                                  |
|--------------|--------------------------------------------------------------|
| **Depth**    | The depth of the chorusing effect                            |
| **Rate**     | Speed of the modulation                                      |
| **Feedback** | How much of the wet signal is fed back into the delay buffer |
| **Blend**    | Wet/Dry signal blend (Left: 0% Wet, Right: 100% Wet)         |

### 9 — Flanger

Flanger effect

| Control      | Description                                                  |
|--------------|--------------------------------------------------------------|
| **Depth**    | The depth of the flanger effect                              |
| **Rate**     | Speed of the modulation                                      |
| **Feedback** | How much of the wet signal is fed back into the delay buffer |
| **Blend**    | Wet/Dry signal blend (Left: 0% Wet, Right: 100% Wet)         |

### 10 — Phaser

6-stage all-pass phaser. Sweeps notches through the signal by cascading phase-shift
all-pass filters and blending the result back with the dry signal.

| Control   | Description                                          |
|-----------|-------------------------------------------------------|
| **Rate**  | Speed of the sweep modulation                         |
| **Blend** | Wet/Dry signal blend (Left: 0% Wet, Right: 100% Wet)  |

### 11 — Auto Pan

Automatically pans the signal between left and right.

| Control        | Description                             |
|----------------|-----------------------------------------|
| **Rate**       | Panning speed.                          |
| **Width**      | Maximum pan amount.                     |
| **Wave Shape** | LFO shape driving the panning movement. |

### 12 — Tremolo

Modulates the output level (amplitude)

| Control        | Description                                 |
|----------------|---------------------------------------------|
| **Rate**       | Tremolo speed.                              |
| **Depth**      | Tremolo intensity.                          |
| **Wave Shape** | LFO shape driving the amplitude modulation. |

### 13 — Delay

Stereo digital delay with an Phased Delay mode the adds a 2.5Hz 2-stage phaser to the delay feedback.
The longer you hold notes and the longer the feedback parameter setting, the more phaser effect the repeats will have.

| Control          | Description                                    |
|------------------|------------------------------------------------|
| **Amount**       | Wet delay level                                |
| **Time**         | The amount of time between the echos           |
| **Feedback**     | Amount of delay output fed back into the input |
| **Phased Delay** | Enabled the phaser effect on the delay repeats |

### 13 — Reverb

Stereo algorithmic reverb effect or more specifically a Hadamard feedback delay network (FDN) reverb. Size takes it from tiny rooms to huge caverns 
with noticeable reflections.

| Control    | Description                        |
|------------|------------------------------------|
| **Amount** | Wet reverb level                   |
| **Size**   | The perceived size of the space    |
| **Length** | How long the reverb takes to decay |

### 15 - Utility Filter

A multi-mode ZDF/TPT state-variable filter (Zavalishin/Simper). It is intended as a utility rather than character filter. It sits after all other 
sound 
modifying elements, other than the final output soft clipper, to give you final control over the frequency of your sound design.

| Control              | Description                                                               |
|----------------------|---------------------------------------------------------------------------|
| **Cutoff Frequency** | 20hz to somewhere between 16.8kHz and 20kHz depending on your sample rate |
| **Resonance**        | Amount of resonance to add at the cut off frequency                       |
| **Mode**             | Choose your filter mode: Low Pass, High Pass, Band Pass, or Notch         |
