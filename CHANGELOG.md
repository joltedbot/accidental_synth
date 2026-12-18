# Changelog

This project has switched from Semantic Versioning to Calendar Versioning.

## 2026.12.17.773

### Added
- New sub frequency high pass filter on the final output to remove sub frequency sidebands or other artifacts created in the effects chain
- A third shape specific parameter on every oscillator, so wave shapes that already use both shape parameters can still set an amount for the **Wave Shape Specific Modulation** destination (`shape_parameter3` in the `[oscillator.*]` patch tables)
- Wave Shape Specific Modulation support for more wave shapes:
  - **Saw** and **Ramp**: a PWM-like duty cycle modulation (**PWM Amount**)
  - **Supersaw**: **Voice Blend Modulation**
  - **AM** and **FM**: **Modulator Modulation**
  - **PM**: **Modulation Amount**
  - **Broken**: **Broken Modulation Amount**
  - **Triangle**, **Phase Distortion Odd** and **Phase Distortion Even**: **Shape Modulation**
- New Mod Matrix destinations: **Portamento Time** and the **Sub Oscillator**, **Oscillator 1**, **Oscillator 2** and **Oscillator 3** mixer levels. None of these have a default route
- New presets: `Canada Mod Keys`, `Digital Breakdown Sequence`, `minor 7 Pad`, `Plucky PD Bass`, `PWM Mod Pad`, `Turbulent Sub`, `Wah Swell Pulse Lead`, `WIP Bass`
- New tests for the output filter and for the third oscillator shape parameter in the patch loader

### Changed 
- Rearranged the Synth tab and tidied the Global panel to make better use of the space after the oscillator panels grew. The portamento time control is now labelled **Portamento Time**
- Doubled the PM wave shape's phase modulation range; the factory presets that use it were adjusted to keep their previous sound
- Tuned the Reverb size and length ranges to limit runaway feedback at maximum length and allow larger sizes
- Updated the `Celestial Pad` preset and renamed `m7 Noise Arp` to `minor 7 Noise Arp`
- Updated the MIDI implementation chart, patch format, controls and signal flow documentation for the output filter, the third oscillator shape parameter and the new Mod Matrix destinations
- Updated dependencies, removed the unused `core-foundation` crate, and updated `deny.toml` for the current dependency tree
- Refactored the unsafe sections of the audio crate to improve their safety

### Fixed
- Fixed the vibrato/mod wheel values for the Analog Nostalgia preset that were no longer accurate after the mod matrix changes
- The patch loader now reads the oscillator vibrato amount as a uni-polar value instead of a bi-polar one
- Fixed the fonts not rendering correctly in the UI (Slint edition and default font families in the theme)
- Fixed the PM wave shape adding 1.0 to its modulation amount when no shape-specific modulation was routed to it
- Fixed a typo in the Oscillator Level labels


## 2026.10.30.733

### Added
- New **Modulation Matrix** tab. Each modulation destination (Vibrato, Filter Cutoff, Oscillator Pitch, Oscillator Clipper Boost, Oscillator Shape Specific, Sample and Hold Input and Clock) has a drop-down that picks the one source that drives it. The sources are None, Velocity, Mod Wheel, Aftertouch, Vibrato LFO, LFO 1, LFO 2, Amp Envelope, Filter Envelope, Envelope 1, Envelope 2, Sample and Hold, and Noise
- Two freely assignable LFOs (LFO 1 and LFO 2) and two freely assignable envelopes (Envelope 1 and Envelope 2) as modulation sources. The LFOs have **Center Value** and **Range** controls for building uni-polar, bi-polar or asymmetric modulation
- New **Sample and Hold** modulation source with selectable input and clock sources, and a new white **Noise** modulation source. When the clock source is Noise, the **Noise Clock Speed** slider sets the rate; it is disabled for any other clock source
- Pulse width modulation (PWM) for the Pulse wave shape as an Oscillator Shape Specific modulation destination
- **Legato mode** for all four envelopes (Amp, Filter, Envelope 1 and Envelope 2). When enabled, a note played while the envelope is already running does not retrigger it
- Internal Clock for Clock Synced LFOs with an internal/midi selection and bpm setting in the settings menu
- MIDI CC control of the modulation source selection (CC 76, 77, 78, 81, 82, 83, 84), the second LFO (CC 92–99), Envelope 2 (CC 30–34), LFO 1 Range and Center Value (CC 115, 116), and legato for each envelope (CC 35, 36, 117, 118)
- `legato_is_enabled` field on every `[envelope.*]` patch table, and `[mod_matrix]` / `[mod_matrix.routes]` patch tables for the new matrix
- Seven new presets: `Ancient Tape Keys`, `Big Unison Bass`, `Dusty Mod Lead`, `Funk Horn Lead`, `Fuzz Drift Bass`, `On`, `Resonant Ringmod Lead`
- Mod matrix documentation in the user manual, README and the docs site

### Changed
- The filter cutoff modulation, vibrato amount, oscillator pitch and clipper boost are now driven by whichever source is routed to them in the Mod Matrix rather than fixed sources
- Reworked how the Pulse wave shape's manual pulse width works so that it is compatible with the mod matrix; the Pulse shape can still receive vibrato modulation
- The Sample and Hold noise clock speed slider now runs in the intuitive direction, faster is to the right
- The Sample and Hold now works with uni-polar sources as well as bi-polar ones
- Renamed the **Arpable Dirty FM** preset to `Dirty FM`
- Normalized the output levels of the factory presets to a more standard level
- Updated all factory presets for the mod matrix, the new Sample and Hold defaults, and envelope legato mode
- Updated the Oxi One instrument definition for all of the new MIDI CCs, and renamed the stale LFO entries for CC 100–114 to match their current functions
- Updated the MIDI implementation chart, patch format, controls and signal flow documentation
- Updated dependencies

### Fixed
- The filter cutoff slider in the UI now properly tracks the value set by MIDI
- Selecting Envelope 2 and changing its parameters now properly updates the values in the module parameters
- Fixed a regression where the Pulse wave shape did not handle receiving no modulation
- Fixed missed parameter updates for the vibrato amount in the oscillator module
- Added the missing Reverb block to the `Dusty Mod Lead` preset
- Corrected the Oxi One definition's "Filter Resolution" parameter name to "Filter Resonance"

## 2026.09.18.681

### Fixed
- The title bar now renders correctly on MacOS Golden Gate 27.0

### Changed
- Updated dependencies including upgrading to Slint 0.18.0 that contained the fix for the title bar in macOS 27.0

## 2026.09.12.675

### Added
- New **Reverb** effect
- **Phased Delay** mode for the Delay effect
- An **Effects MIDI Channel** for controlling all the effects parameters, independent of the main input channel. Configurable in the settings menu.
- Sample rate reduction added to the BitCrusher effect alongside its existing bit-depth reduction
- Oxi One instrument definition files for both the main and effects MIDI CCs
- Initial D2-based architecture diagram of the application
- Expanded MIDI channel-handling test coverage, including tests for the new effects MIDI channel
- New tests for the Reverb effect

### Fixed
- BitCrusher no longer chirps on the final step of a decaying note; it now fuzzes out into silence as intended
- Resolved a conflict between pitch bend and portamento that could sometimes cause the pitch to run away to the maximum or minimum frequency
- Retuned the main filter's makeup gain coefficients back to unity gain; the previous fix left an overly hot signal that was causing downstream issues for the level-based effects

### Changed
- Upgraded the Phaser effect from 4 stages to 6, as it was sounding very weak in several scenarios
- Retuned the Phaser's frequency values and how the Delay effect blends its echoes with the dry signal
- Removed BitCrusher's post-effect gain cut; no longer needed now that bit reduction uses floor instead of ceiling and no longer exceeds unity gain
- Updated factory presets for the BitCrusher and Reverb changes
- Updated documentation for the effects MIDI channel, BitCrusher, Reverb, and Phaser/Delay changes
- Updated dependencies

## 2026.09.03.649

### Added
- New **Phaser** effect
- New **Utility Filter** effect: a multi-mode resonant state-variable filter (Low Pass, High Pass, Band Pass, Notch) with mode selection
- Two new **Phase Distortion** oscillators (Even and Odd harmonic variants). A somewhat different take on standard phase modulation oscillators
- Six new presets: `Celestial Pad`, `FM Organ Lead`, `Modulated Bass`, `Phase Bass`, `Phase Distortion Bass`, `Reese Bass`
- Expanded unit and integration test coverage across the effects, filter, velocity curve, and numeric casting helpers

### Fixed
- MIDI CC #123 (All Notes Off) is no longer ignored while the sustain pedal is held; it now moves the envelope into its release phase just as a note-off would with sustain off
- Deleting a preset now removes the patch currently shown in the dropdown even if the selection was never changed; the dropdown is also initialised and refreshed correctly after creating a new patch
- LFO clock-sync enabled patches now load the correct rate
- Several Serde serialization/deserialization issues affecting LFO parameters in patch files
- The Wavefolder's asymmetric toggle now follows the switch position instead of always running in asymmetric mode
- Per-oscillator pulse-width control now sweeps the full 0–100% duty cycle instead of only 50–100%
- The Flanger blend control no longer loses comb filtering away from 50%; wet and dry are now combined at a fixed 50% to form the effect, then blended against the dry signal by the slider
- Velocity curve can once again be set steeper than linear, and the no-velocity (0.0) setting is preserved by the range guard
- Presets now display the velocity-curve value actually used by the engine
- Fixed several unsafe or lossy numeric casts by routing them through dedicated checked casting helpers
- MIDI clock **Stop** and **Reset** are now properly handled as non-channel real-time messages
- Corrected the Chebyshev Polynomial saturation mode equation it is now correct and much stronger wave shaping

### Changed
- **Preset and patch files are now TOML instead of JSON** and were cleaned up to make them much easier to read and edit
- Added a new abstraction layer between the patch file format and the engine's internal state. 
  and future code changes or added parameters can load older patches without breaking them
- Several useless fields were removed from the patches as they were artifacts of how they were produced and didn't impact the output
- Gain compensation on the main ladder filter so perceived bass level stays consistent as resonance increases
- Patch files now keep a stable, readable table order (patch data structures switched from `HashMap` to `IndexMap`); all factory presets regenerated in the canonical order
- The Compressor, Clipper, and Gate Clipper thresholds now follow an exponential curve making it easier to control 
- The Gate's post-gate makeup gain is now a post-gate gain *cut*
- Increased the maximum makeup gain on the Clipper and Compressor
- Reworked how the effects module exchanges data with the UI to match the other modules, including static effect names
- Normalizing factory preset output levels toward a consistent reference level
- Updated the user manual and patch-format documentation for the new oscillators and effects
- Updated dependencies

## 2026.08.04.588

### Added
 - Tool tips on hover for vertical sliders where space doesn't permit a fixed value field as well as for the mixer balance horizontal sliders
 - New preset `Degraded Phase Lead` 
 - You can now hit enter to save a preset if the preset name text box is selected and not empty
 - New Saturation effect type `OpAmp Like Soft Clipping` based on a tanh soft clipping
 - A soft clipper to the output after the output level mixer to prevent the output exceeding 0 dbfs 
 - Output Soft Clipping disable/enable switch in the settings menu
 - A `Help` menu bar item in the macOS menu bar at the top of the screen. It provides the user access to various documentation and the user 
   patches directory

### Fixed
- The aliasing noise on the Square, Pulse, Saw, Supersaw, and Ramp wave shapes with PolyBlep and Triangle wave shape with PolyBlamp
- Several presets needed to be adapted for recent changes to the Flanger and Saturation effects
- Resolved a potential bug in deserializing presets where the soft clipper would silently override and turn the soft clipping on even if the patch had it set to off
- An order of operations issue in the sine oscillator that made it start slightly past the proper phase 0.0 first sample

### Changed
- The depth of the Flanger effect was very small so I updated it to give it more flange
- The saturation effect type `Soft Clipping` is now called `Diode Like Soft Clipping` to distinguish it from the new tanh soft clipping type 
- Updated the documentation
- Update dependencies including adding the `open` crate used by the new help menu

## 2026.07.26.562

### Added
- New preset `Electric Metallic Lead`

### Fixed
- Regression in Saturation's mode selector: the drop-down index wasn't converted to/from a normalized 0.0-1.0 value the way Autopan and Tremolo's now are, so it stopped selecting the correct saturation mode; factory patches updated to match
- Updated and additions to the manual (oscillator boost, filter envelope modes, effects descriptions, Chorus voice count, Apple Gatekeeper)

### Changed
- Updated the README screenshots to represent the current UI state
- Updated dependencies

## 2026.07.20.553

### Added
- New Chorus effect (stereo chorus, or a crude Leslie-cabinet simulation at 100% wet blend), plus a Chorus Organ preset
- New Flanger effect
- New mdBook-based user manual, replacing the scattered markdown docs, including a block diagram of the signal flow, now auto-published to GitLab Pages on every push to `main`
- Post-crush, pre-blend gain-cut slider for the BitCrusher effect
- Integration tests covering adversarial and malformed patch files (out-of-range values, divide-by-zero, NaN, and infinity)
- `cargo-deny` configuration for dependency license/advisory auditing
- `#[serde(default)]` applied to `ModuleParameters` and every nested patch parameter struct, so a field added in a future update no longer breaks loading of previously saved user patches
- New preset `Hard Bass Pulse`

### Fixed
- Security: `assign_from` now clamps deserialized envelope attack/decay/release values to their valid range, same as the UI-driven path, preventing malformed patches from loading out-of-range values
- Security: fixed a divide-by-zero when portamento time was set to 0 buffers
- Keyboard pitch bend range no longer falls back to an invalid value (0, outside the 2-12 semitone range) when missing from a patch; now defaults to 12 semitones, matching the Init patch
- Filter cutoff frequency no longer silently falls back to 0 Hz (a fully closed, silent filter) when missing from a patch; now defaults to 16800 Hz, matching the Init patch
- WaveShape indexing bug that prevented MIDI CC from properly addressing all wave shapes
- Autopan and Tremolo effects were stuck on the sine wave shape due to a normalized-value bug, including a related off-by-one indexing error and incorrect float-to-combobox-index denormalization
- Oscillator and effect index mismatches in factory patches introduced by the PM oscillator and Autopan/Tremolo wave shape changes
- Inverse envelope mode no longer runs away toward infinity instead of stopping at 1.0 when returning to the ground state
- Filter response to the inverse envelope now correctly runs from the base frequency up to the filter cutoff
- LFOs could not be set to a 0 range/amount
- Gate Clipper effect now behaves as an actual clipper and shares its controls with the Clipper effect
- Supersaw level and default voice blend were too subdued
- Various MIDI byte-handling issues
- Delay effect UI spacing issue
- Settings window was cutting off patch text fields
- The example "Saw Lead" patch in the manual was broken due to a missing clock parameter
- Inaccuracies in the patch format reference documentation
- Inconsistent naming and UI defaults for the PM oscillator
- All the presets that had mixer levels incorrectly set to 1.0002447 are no set to the max value 1.0

### Changed
- Default output mixer level raised from 0.5 to 0.8 to match the Init patch
- Renamed the Bit Shifter effect to BitCrusher (its correct name)
- Updated the default Mod Wheel LFO rate from 10 Hz to 2 Hz in the factory presets
- Updated and improved several factory presets and revising the Init patch's envelope settings
- Changed how the build number is generated so it's derived from the date rather than a git commit count/env var
- Updated dependencies, including unpinning Slint from 0.16.1 to 0.17.1 now that the combobox popup clipping regression is resolved
- Removed an "understand anything" tool output directory that had been accidentally checked into the repo
- Renamed the "Ambient Drone" preset to "Noisecore Drone" to better reflect the sound

## 2026.07.04.1

### Added
- New `PM` Phase Modulation Oscillator 
- New `Phase Mod Bass Pulse` preset

### Fixed
- Negative pitch envelope values work again resolving a regression introduced in a previous update 
- LFO frequency display values now correctly show clock divisions rather than frequency when loading a patch with clock sync enabled
- Oscillator parameter display values now update properly when the wave shape is changed

### Changed
- Updated dependencies
- Updated the README screenshots to represent the current UI state
- Updated the CC number of the Mod Wheel LFO Key Sync from 115 to 110 so that it was next to the other ModWheel CC numbers
- Tweaked the global panel layout in the UI to take up the ugly extra space
- Added additional missing logging in various files to provide more debug and tracing coverage

## 2026.06.30.1

### Fixed
- Slint version rolled back from 1.17.0 to 1.16.1 because of a regression in how it renders combobox popups causing it to clip at the Window 
  boundary
- Fixed the noise that occurred when changing audio input channels while audio is playing due to samples still in the output frame
- Fixed a race condition in the midi crate that was causing stuck notes in some situation with multiple midi devices being played in the same midi network at the same time

## 2026.06.28.1

### Added
- MIDI clock sync for LFOs: LFO rates can lock to the incoming MIDI clock in 32nd-note intervals, phase-synced to the beat
- MIDI clock BPM display in the application header
- Key sync (MIDI note-on) feature for the LFOs, including MIDI CC control and UI updates
- Voice blend control for the supersaw oscillator, plus a detune control in the UI
- Blend control for the Bit Shifter, Wave Rectifier, and Compressor effects
- Display values for the Oscillator panel controls
- Display values for the Filter option panel controls
- New presets
- Integration tests verifying the engine starts up and generates sound on a MIDI gate-on command
- MIDI Transport Stop messages reset the midi clock BPM detection to 0

### Fixed
- Security: f32 values deserialized from patch files are now validated and sanitized, preventing a malicious patch from passing `f32::INFINITY` to the filter cutoff and resonance
- Security: potential use-after-free in the audio device stop function
- Security: unhandled error in the patch generation function
- Security: unchecked array access
- The f64-to-f32 clamping helper was cutting off negative sample values
- Phase precision issue in the oscillators and LFOs at the slowest BPM and LFO intervals (processing switched from 32-bit to 64-bit)
- Impossible default for the AM oscillator amount
- Default values for the supersaw detune and voice blend
- Wave-shape-specific oscillator parameters now receive proper defaults in the UI when the wave shape changes
- Regression that hid the units on the oscillator coarse and fine tune control labels
- Fine tune cents display value now updates correctly when a patch is loaded
- Aftertouch scaling so the boost is no longer weak when the base oscillator boost is set very low
- Audio output device list no longer incorrectly includes input devices
- Numerous Clippy pedantic casting warnings

### Changed
- Completed the migration from CPAL to coreaudio-rs, removing the unmaintained CPAL dependency; audio output now supports i8, i16, i24, i32, and f32 sample formats
- MIDI system message handling updated to properly handle clock and reset messages
- Increased the maximum patch file size used to filter out invalid JSON, allowing for formatting variation and headroom for new fields
- Updated PATCHES.md to document the new patch format (clock and LFO sync fields)
- Updated existing presets to incorporate the new defaults and key/clock sync fields
- Updated dependencies

## [2026.05.10.1] - 2026-05-10

### Added
- New `Broken` waveform oscillator
- 3 New presets

### Fixed
- The Wave Rectifier effect now correctly labels the half and full wave modes
- Updated the README with more accurate information and a second screenshot
- The Wave folder effect negative amount label now correctly follows the enabled state of the negative amount slider
- The pitch envelope now has correct logic for positive and negative envelope amounts and the inverted mode

### Changed
- Changed the release build time that is used for CalVer version numbers to local time rather than UTC time so the relase number and release date match
- Updated dependencies
- Started the move to coreaudio-rs for audio processing by cleaning up the audio crates device enumeration function
- The slider for pitch envelope per oscillator is now a bipolar slider allowing the new logic for negative envelope amounts to be applied



## [2026.05.07.1] - 2026-05-7

### Fixed
 - LFO default frequency value display now correctly reflects the patch file value
 - AM Oscillator Ring Mod Amount default is now set to AM by default rather than full ring mode by default
 - Full & Half wave rectifier effects were labeled backwards
 - Bumped some dependency versions
 - Various formatting and linting fixes

### Changed
 - Effect names are now shown in the patch files to make it easier to identify them if editing manually
 - Updated the supersaw to try and match the original detune spread better

## [2026.05.03.1] - 2026-05-03

### Added
- Pitch envelope: a single ADSR envelope with independent per-oscillator amount controls
- MIDI CC control for pitch envelope parameters and per-oscillator pitch envelope amounts

### Fixed
- ToggleSwitch UI: MIDI and patch changes now correctly update the toggle state after manual interaction
- Sustain pedal switch: completed missing MIDI and patch update connectivity
- Envelope display bug: attack, decay, and release values were displayed on a linear scale but are stored via a two-segment exponential curve; sliders now correctly reflect loaded values
- `UIEnvelope` decay field was incorrectly reading release constants, causing decay and release to show the same value after patch load
- Wavefolder asymmetric mode: negative folding side never fired due to an incorrect parameter index check; asymmetric mode now applies independent positive and negative folding as intended
- Wavefolder enable toggle was not correctly restoring the negative folding slider after being disabled and re-enabled
- LFO default range and all preset LFO values corrected to valid normalized range
- Several small formatting and naming fixes

### Changed
- Slider track size increased; global panel layout cleaned up
- Version scheme updated from SemVer to CalVer


## [0.2.0] - 2026-04-21

### Added
- Complete user patch system: save, load, delete, and list patches; user patches persist to `~/Library/Application Support/AccidentalSynthesizer/patches/`
- System patches embedded at compile time and prefixed with `*` (e.g. `*1 - Init`) to distinguish them from user patches
- Patch numbers for stable ordering via MIDI program change (sorted by modification date)
- Type wrappers for module parameters enabling human-readable values in patch JSON files
- File size validation for patch loading (patches limited to 5 KB)
- Program change support for patch selection via MIDI
- Sustain pedal CC handling and sustain pedal button in the main UI for visual feedback and manual toggle
- Save feedback in the UI: success, failure, and file-already-exists messages shown after a patch save operation
- Patches and presets unified into a single patch list in the main window header
- Structured logging throughout `accsyn-engine` and `accsyn-midi` (all log macros include `target:` for log filtering)

### Fixed
- Security: path traversal vulnerability in patch saving
- Security: filename sanitization for patch save and load operations
- Security: replaced deprecated `std::env::home_dir()` with `dirs` crate
- Security: malformed or truncated MIDI messages no longer panic the MIDI input thread (added length guards)
- Security: MIDI note number out of valid range no longer panics the engine (index masked to 0–127)
- Security: removed `panic!` from CoreAudio `extern "C"` device callback — panicking across FFI boundary is undefined behaviour
- Security: MIDI connection reload failure no longer kills the device-management thread
- Pulse waveform x-coordinate rollover crash (unbounded growth exceeding type max)
- Oscillator x-position rollover with bounds check and rollover mechanism
- AM waveform regression where ring-mod parameter was not applied
- Filter state not resetting between patches when filter envelope or LFO was engaged
- Effects UI binding bug causing stale control states (declarative vs. imperative conflict)
- Wave shape parameter labels not updating correctly when switching patches
- Program change out-of-range event crashing the update event listener thread (`return` → `continue`)
- TOCTOU race in patch deletion — deletion is now by name, not index
- Filter modulation early-return bug preventing internal state reset on patch change
- Patch balance default corrected (0.0 → 0.5; center = normalized 0.5)
- Velocity curve using normalized instead of raw value during save/load

### Changed
- Polarity toggle relocated from oscillator section to Settings panel
- MIDI node display relocated to application header bar
- Visual improvements: window width, font selection, panel separation, colour scheme
- Replaced `.expect()` / `.unwrap()` panics on channel sends in engine, audio, and MIDI threads with graceful error logging
- Clippy pedantic cast warnings resolved across all crates
- CPAL pinned to v0.17.1 (v0.17.2+ broken on macOS)

## [0.1.4] - 2026-02-07

### Fixed
- Bumped the dependencies to the latest versions
- Fixed the defaults for the Autopan and Tremolo effects that didn't match the UI
- Reworked the inverted mode in the envelopes so that it now works as expected

### Changed
- Major restructured of the project from a single monolithic binary crate to several library crates and a binary crate for main and the UI.
- Reduced the release build time from 30 minutes to < 2 minutes with the restructure and turning the build paramaters

## [0.1.3] - 2026-02-03

### Added
- Saturation effect with multiple saturation modes
- Compressor-type effect
- Auto Pan effect
- Tremolo effect
- Delay effect

### Fixed
- Optimized delay buffer implementation using direct indexing vector
- Fixed buffer rollover crash in delay effect
- Fixed brittle tests in effects.rs

### Changed
- Updated dependencies to latest versions
- Updated screenshot in README with newest features

## [0.1.2] - 2026-01-11

### Added
- Midi Implementation markdown file in root folder
- A switch to invert the polarity of output to work around phase cancelation issues
- A new gate effect that acts like an inverted clipper

### Fixed
- Oscillator 3 was not responding to MIDI CC 18 to modulate its parameter 1.

### Changed
- Updated the dependencies to the latest versions
- Various code cleanup and refactoring improvements

## [0.1.1] - 2026-01-11

### Added
- Effects system with multiple audio effects:
  - Wave folder (optionally asymmetrical)
  - Clipper with notch option
  - Bit Shifter effect
  - Full-wave and half-wave rectifiers
- MIDI aftertouch (channel pressure) now controls oscillator clipper boost
- Strum crate for improved enum maintainability

### Fixed
- Oscillator wave shape switching issue that prevented switching from sine to triangle

### Changed
- Refactored LFO parameter handling to use an array of structs (matching oscillators and envelopes pattern)
- Various code cleanup and refactoring improvements

## [0.1.0] - Initial Release

### Added
- Four-oscillator mono synthesizer with multiple waveforms (sine, saw, square, triangle, noise, pulse, supersaw, FM, AM)
- Resonant lowpass filter with key tracking and envelope modulation
- ADSR envelopes for amplitude and filter
- Two LFOs for modulation
- Native UI built with Slint framework
- MIDI input support (Note On/Off, Velocity, Pitch Bend, Control Change, Channel Pressure)
- Virtual MIDI input device for DAW integration
- Hot-swappable MIDI and audio devices
- CoreAudio integration for macOS
- Settings panel for device selection and configuration
