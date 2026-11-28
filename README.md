# Accidental Synthesizer (AccSyn)

Standalone, native UI, four‑oscillator mono synthesizer written in Rust.

[![Pipeline Status](https://gitlab.com/joltedbot-public/accidental-synth/badges/main/pipeline.svg)](https://gitlab.com/joltedbot-public/accidental-synth/-/pipelines)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache%202.0-blue.svg)](LICENSE)
[![Latest Tag](https://img.shields.io/gitlab/v/tag/joltedbot-public/accidental-synth)](https://gitlab.com/joltedbot-public/accidental-synth/-/tags)

---

## Overview
Accidental Synthesizer (AccSyn) is a standalone four‑oscillator mono synth for macOS, built in Rust with a Slint UI. 

AccSyn is a native macOS app not a plugin. It is designed more to fit into a dawless jam than a recording session. 
It is not an emulation of a hardware synth or trying to give you every feature. Hopefully, though, it leads you to make some sounds you wouldn't 
normally make.

## User Manual
There is a manual for AccSyn available [here](https://accidental-synth-d0d73b.gitlab.io/)

It is still something of a work in progress but it explains the controls and settings. It also has a Midi Implementation Chart, and instructions for 
how to create and edit your own patches manualy is you are so inclined.

## Project Status
Accidental Synthesizer is a working, playable synthesizer. The synth voice, MIDI integration, audio output, and UI are all fully connected and 
functional. It is however in active development and so things will change over time. 

__NOTE:__ The macOS release binaries are unsigned. I can't justify paying Apple just to be able to give my software away for free.

If you want to run it you can either use the normal `Privacy & Security` settings in the UI or run the usual `xattr` cli commands. But make 
sure you know what you're doing first and why you have to do this little dance.


## Features
Current:
- Four-oscillator mono synth voice with multiple waveforms (sine, triangle, square, saw, pulse, ramp, supersaw, AM, FM, PM, Broken, phase distortion with even or odd harmonics, and noise); the supersaw offers detune and voice-blend controls
- Resonant lowpass filter with key tracking, a dedicated envelope, and modulation from any matrix source
- Modulation matrix: pick the source for each modulation destination (vibrato depth, filter cutoff, oscillator pitch, oscillator clipper boost, pulse width / shape, portamento time, sample-and-hold input and clock, and per-oscillator levels) from velocity, mod wheel, aftertouch, any LFO or envelope, the sample and hold, or white noise
- Four ADSR envelopes (amplitude, filter, and two freely assignable) and three LFOs (a dedicated vibrato LFO and two freely assignable, with adjustable center and range), each LFO with optional clock sync (internal clock or MIDI clock) and key sync
- Audio effects, processed in series: saturation, compressor, wave folder, bit crusher, clipper, gate, rectifier, chorus, flanger, phaser, auto 
  pan, tremolo, delay, reverb, and a utility filter (multi-mode resonant state-variable filter)
- Output soft clipper to protect your hearing from unexpectedly loud patches; can be enabled/disabled in the settings menu
- Preset & user patch system: save, load, and delete user patches; factory patches loaded in the app
- MIDI input: Note On/Off, Velocity, Pitch Bend, Control Change, Channel Pressure, Sustain Pedal, Program Change, MIDI Clock (selectable as the clock source, with header BPM display), Stop, and System Reset (see implementation chart in the 
  [manual](https://accidental-synth-d0d73b.gitlab.io/midi-implementation.html))
- Virtual MIDI input device for DAW integration; omni mode or per-channel filtering
- Hot-swappable MIDI and audio devices
- Native macOS UI

## Quick Start

### Prerequisites
- Rust (stable, edition 2024). No specific toolchain version required.
- macOS (Apple Silicon) -- It might work on Intel macOS but I can't test that myself.
- No external system dependencies beyond those pulled via Cargo. 
- On macOS, the app is not code‑signed; you may need to allow running apps from unidentified developers in System Settings.

### Build
```bash
cargo build --release
```


### Run
```bash
./accidental-synth
```


## Usage
1. Connect your MIDI input device and ensure your audio output device is available. Both MIDI and audio devices are hot-swappable.
2. Run accidental-synth. By default, it will choose the first MIDI input and first audio output device it discovers. You can change them in the
   settings panel (gear icon, top right).
3. Play from a MIDI keyboard, sequencer, or arpeggiator.

### MIDI
- AccSyn also presents itself as a MIDI input device in CoreMIDI so you can use it directly from a DAW or other tools.
- It is basically fully controllable with midi CC
- It defaults to omni-channel mode but you can change that in the settings panel
- Supported messages: Note On/Off, Velocity, Pitch Bend, Control Change (see the [MIDI Implementation Chart](https://accidental-synth-d0d73b.gitlab.io/midi-implementation.html)).

### Audio
- By default, the first CoreAudio output device is selected at startup. You can select other devices in the settings panel.
- Mono devices will use the left channel only and for devices with 2 or more channels you get independently selectable stereo channels.
- Audio devices are hot-swappable - the app will automatically detect when devices are connected or disconnected.

### CLI Commands
```
Usage: accidental-synth [OPTIONS]

Options:
  -h, --help      Print help
  -V, --version   Print version
```

## UI


Screenshot:

![AccSyn UI](crates/accidental-synth/ui/images/screenshot.png)
![Effects Panel](crates/accidental-synth/ui/images/screenshot_fx.png)

## License
Licensed under the Apache License, Version 2.0. See the [LICENSE](LICENSE) file for details.

## Links
- Repository: https://gitlab.com/joltedbot-public/accidental-synth
- Issues: https://gitlab.com/joltedbot-public/accidental-synth/-/issues
- User Manual & MIDI Implementation Chart: https://accidental-synth-d0d73b.gitlab.io/
