# Effects MIDI Channel Implementation Chart

**Manufacturer:** Dave White
**Model:** Accidental Synthesizer (AccSyn)
**Version:** v2026.09.11.670
**Date:** 2026-09-11

The Effects MIDI Channel is a second, optional MIDI channel (configured
separately from the main input channel, see [MIDI
Implementation](midi-implementation.md)) dedicated to controlling the effects
chain. It accepts **Control Change messages only** — Note On/Off, Pitch Bend,
Program Change, Aftertouch, System Realtime, and every other message type are
dropped on this channel. 

When conflicts arise between the channel chosen for the main midi implemenation and this effects implementation, the main midi input wins and effects midi control is not accessable. 

---

### Basic Information, MIDI Timing & Synchronization, and Extensions Compatibility

| Function                                            | Transmitted/Export | Recognized/Import | Remarks                                                                                                                     |
|-----------------------------------------------------|--------------------|--------------------|-------------------------------------------------------------------------------------------------------------------------- |
| **1. Basic Information**                            |                    |                    |                                                                                                                             |
| MIDI channels                                       | No                 | 1-16               | No omni mode; must be explicitly set to a single channel via the UI to activate. Disabled by default. CC messages only    |
| Note numbers                                        | No                 | No                 |                                                                                                                             |
| Program change                                      | No                 | No                 |                                                                                                                             |
| Bank Select response?                               | No                 | No                 |                                                                                                                             |
| **Modes supported:**                                |                    |                    |                                                                                                                             |
| Mode 1: Omni-On, Poly                               | No                 | No                 |                                                                                                                             |
| Mode 2: Omni-On, Mono                                | No                 | No                 |                                                                                                                             |
| Mode 3: Omni-Off, Poly                              | No                 | No                 |                                                                                                                             |
| Mode 4: Omni-Off, Mono                              | No                 | No                 |                                                                                                                             |
| Multi Mode                                          | No                 | No                 |                                                                                                                             |
| Note-On Velocity                                    | No                 | No                 |                                                                                                                             |
| Note-Off Velocity                                   | No                 | No                 |                                                                                                                             |
| Channel Aftertouch                                  | No                 | No                 |                                                                                                                             |
| Poly (Key) Aftertouch                               | No                 | No                 |                                                                                                                             |
| Pitch Bend                                          | No                 | No                 |                                                                                                                             |
| Active Sensing                                      | No                 | No                 |                                                                                                                             |
| System Reset                                        | No                 | No                 |                                                                                                                             |
| Tune Request                                        | No                 | No                 |                                                                                                                             |
| **Universal System Exclusive:**                     |                    |                    |                                                                                                                             |
| Sample Dump Standard                                | No                 | No                 |                                                                                                                             |
| Device Inquiry                                      | No                 | No                 |                                                                                                                             |
| File Dump                                           | No                 | No                 |                                                                                                                             |
| MIDI Tuning                                         | No                 | No                 |                                                                                                                             |
| Master Volume                                       | No                 | No                 |                                                                                                                             |
| Master Balance                                      | No                 | No                 |                                                                                                                             |
| Notation Information                                | No                 | No                 |                                                                                                                             |
| Turn GM1 System On                                  | No                 | No                 |                                                                                                                             |
| Turn GM2 System On                                  | No                 | No                 |                                                                                                                             |
| Turn GM System Off                                  | No                 | No                 |                                                                                                                             |
| DLS-1                                               | No                 | No                 |                                                                                                                             |
| File Reference                                      | No                 | No                 |                                                                                                                             |
| Controller Destination                              | No                 | No                 |                                                                                                                             |
| Key-based Instrument Ctrl                           | No                 | No                 |                                                                                                                             |
| Master Fine/Coarse Tune                             | No                 | No                 |                                                                                                                             |
| Other Universal System Exclusive                    | No                 | No                 |                                                                                                                             |
| **Manufacturer or Non-Commercial System Exclusive** | No                 | No                 |                                                                                                                             |
| **NRPNs**                                           | No                 | No                 |                                                                                                                             |
| **RPNs:**                                           |                    |                    |                                                                                                                             |
| RPN 00 (Pitch Bend Sensitivity)                     | No                 | No                 |                                                                                                                             |
| RPN 01 (Channel Fine Tune)                          | No                 | No                 |                                                                                                                             |
| RPN 02 (Channel Coarse Tune)                        | No                 | No                 |                                                                                                                             |
| RPN 03 (Tuning Program Select)                      | No                 | No                 |                                                                                                                             |
| RPN 04 (Tuning Bank Select)                         | No                 | No                 |                                                                                                                             |
| RPN 05 (Modulation Depth Range)                     | No                 | No                 |                                                                                                                             |
| **2. MIDI Timing and Synchronization**              |                    |                    |                                                                                                                             |
| MIDI Clock                                          | No                 | No                 |                                                                                                                             |
| Song Position Pointer                               | No                 | No                 |                                                                                                                             |
| Song Select                                         | No                 | No                 |                                                                                                                             |
| Start                                               | No                 | No                 |                                                                                                                             |
| Continue                                            | No                 | No                 |                                                                                                                             |
| Stop                                                | No                 | No                 |                                                                                                                             |
| MIDI Time Code                                      | No                 | No                 |                                                                                                                             |
| MIDI Machine Control                                | No                 | No                 |                                                                                                                             |
| MIDI Show Control                                   | No                 | No                 |                                                                                                                             |
| **3. Extensions Compatibility**                     |                    |                    |                                                                                                                             |
| General MIDI compatible?                            | No                 | No                 |                                                                                                                             |
| Is GM default power-up mode?                        | No                 | No                 |                                                                                                                             |
| DLS compatible?                                     | No                 | No                 |                                                                                                                             |
| (DLS File Types)                                    | No                 | No                 |                                                                                                                             |
| Standard MIDI Files                                 | No                 | No                 |                                                                                                                             |
| XMF Files                                           | No                 | No                 |                                                                                                                             |
| SP-MIDI compatible?                                 | No                 | No                 |                                                                                                                             |

---

## Control Number Information

| Control # | Function                                            | Transmitted (Y/N) | Recognized (Y/N) | Remarks |
|-----------|------------------------------------------------------|--------------------|-------------------|---------|
| 0         |                                                        | N                  | N                 |         |
| 1         | Saturation Enable/Disable                             | N                  | Y                 |         |
| 2         | Saturation Type                                       | N                  | Y                 |         |
| 3         | Saturation Amount                                     | N                  | Y                 |         |
| 4         | Saturation Gain Cut                                   | N                  | Y                 |         |
| 5         | Saturation (reserved)                                 | N                  | Y                 |         |
| 6         |                                                        | N                  | N                 |         |
| 7         | Colour Compressor Enable/Disable                      | N                  | Y                 |         |
| 8         | Colour Compressor Threshold                           | N                  | Y                 |         |
| 9         | Colour Compressor Ratio                               | N                  | Y                 |         |
| 10        | Colour Compressor Makeup Gain                         | N                  | Y                 |         |
| 11        | Colour Compressor Dry/Wet Blend                       | N                  | Y                 |         |
| 12        |                                                        | N                  | N                 |         |
| 13        | Wave Folder Enable/Disable                            | N                  | Y                 |         |
| 14        | Wave Folder Fold Amount                               | N                  | Y                 |         |
| 15        | Wave Folder Negative Fold Enable/Disable              | N                  | Y                 |         |
| 16        | Wave Folder Negative Fold Amount                      | N                  | Y                 |         |
| 17        | Wave Folder (reserved)                                | N                  | Y                 |         |
| 18        |                                                        | N                  | N                 |         |
| 19        | Bit Crusher Enable/Disable                            | N                  | Y                 |         |
| 20        | Bit Crusher Sample Rate Reduction                     | N                  | Y                 |         |
| 21        | Bit Crusher Bit Depth                                 | N                  | Y                 |         |
| 22        | Bit Crusher Dry/Wet Blend                             | N                  | Y                 |         |
| 23        | Bit Crusher (reserved)                                | N                  | Y                 |         |
| 24        |                                                        | N                  | N                 |         |
| 25        | Clipper Enable/Disable                                | N                  | Y                 |         |
| 26        | Clipper Threshold                                     | N                  | Y                 |         |
| 27        | Clipper Pre-Clip Boost                                | N                  | Y                 |         |
| 28        | Clipper Post-Clip Makeup Gain                         | N                  | Y                 |         |
| 29        | Clipper Notch Mode Enable/Disable                     | N                  | Y                 |         |
| 30        |                                                        | N                  | N                 |         |
| 31        | Gate Clipping Enable/Disable                          | N                  | Y                 |         |
| 32        | Gate Clipping Threshold                               | N                  | Y                 |         |
| 33        | Gate Clipping Pre-Gate Cut                            | N                  | Y                 |         |
| 34        | Gate Clipping Post-Gate Makeup Gain                   | N                  | Y                 |         |
| 35        | Gate Clipping Notch Mode Enable/Disable               | N                  | Y                 |         |
| 36        |                                                        | N                  | N                 |         |
| 37        | Wave Rectifier Enable/Disable                         | N                  | Y                 |         |
| 38        | Wave Rectifier Full Wave Mode Enable/Disable          | N                  | Y                 |         |
| 39        | Wave Rectifier Dry/Wet Blend                          | N                  | Y                 |         |
| 40        | Wave Rectifier (reserved)                             | N                  | Y                 |         |
| 41        | Wave Rectifier (reserved)                             | N                  | Y                 |         |
| 42        |                                                        | N                  | N                 |         |
| 43        | Chorus Enable/Disable                                 | N                  | Y                 |         |
| 44        | Chorus Depth                                          | N                  | Y                 |         |
| 45        | Chorus Rate                                           | N                  | Y                 |         |
| 46        | Chorus Feedback                                       | N                  | Y                 |         |
| 47        | Chorus Dry/Wet Blend                                  | N                  | Y                 |         |
| 48        |                                                        | N                  | N                 |         |
| 49        | Flanger Enable/Disable                                | N                  | Y                 |         |
| 50        | Flanger Depth                                         | N                  | Y                 |         |
| 51        | Flanger Rate                                          | N                  | Y                 |         |
| 52        | Flanger Feedback                                      | N                  | Y                 |         |
| 53        | Flanger Dry/Wet Blend                                 | N                  | Y                 |         |
| 54        |                                                        | N                  | N                 |         |
| 55        | Phaser Enable/Disable                                 | N                  | Y                 |         |
| 56        | Phaser Rate                                           | N                  | Y                 |         |
| 57        | Phaser Dry/Wet Blend                                  | N                  | Y                 |         |
| 58        | Phaser (reserved)                                     | N                  | Y                 |         |
| 59        | Phaser (reserved)                                     | N                  | Y                 |         |
| 60        |                                                        | N                  | N                 |         |
| 61        | Auto Pan Enable/Disable                               | N                  | Y                 |         |
| 62        | Auto Pan Rate                                         | N                  | Y                 |         |
| 63        | Auto Pan Width                                        | N                  | Y                 |         |
| 64        | Auto Pan Wave Shape                                   | N                  | Y                 |         |
| 65        | Auto Pan (reserved)                                   | N                  | Y                 |         |
| 66        |                                                        | N                  | N                 |         |
| 67        | Tremolo Enable/Disable                                | N                  | Y                 |         |
| 68        | Tremolo Rate                                          | N                  | Y                 |         |
| 69        | Tremolo Depth                                         | N                  | Y                 |         |
| 70        | Tremolo Wave Shape                                    | N                  | Y                 |         |
| 71        | Tremolo (reserved)                                    | N                  | Y                 |         |
| 72        |                                                        | N                  | N                 |         |
| 73        | Delay Enable/Disable                                  | N                  | Y                 |         |
| 74        | Delay Amount                                          | N                  | Y                 |         |
| 75        | Delay Time                                            | N                  | Y                 |         |
| 76        | Delay Feedback                                        | N                  | Y                 |         |
| 77        | Delay Phased Delay Enable/Disable                     | N                  | Y                 |         |
| 78        |                                                        | N                  | N                 |         |
| 79        | Reverb Enable/Disable                                 | N                  | Y                 |         |
| 80        | Reverb Amount                                         | N                  | Y                 |         |
| 81        | Reverb Size                                           | N                  | Y                 |         |
| 82        | Reverb Length                                         | N                  | Y                 |         |
| 83        | Reverb (reserved)                                     | N                  | Y                 |         |
| 84        |                                                        | N                  | N                 |         |
| 85        | Utility Filter Enable/Disable                         | N                  | Y                 |         |
| 86        | Utility Filter Cutoff                                 | N                  | Y                 |         |
| 87        | Utility Filter Resonance                              | N                  | Y                 |         |
| 88        | Utility Filter Mode                                   | N                  | Y                 |         |
| 89        | Utility Filter (reserved)                             | N                  | Y                 |         |
| 90        |                                                        | N                  | N                 |         |
| 91        |                                                        | N                  | N                 |         |
| 92        |                                                        | N                  | N                 |         |
| 93        |                                                        | N                  | N                 |         |
| 94        |                                                        | N                  | N                 |         |
| 95        |                                                        | N                  | N                 |         |
| 96        |                                                        | N                  | N                 |         |
| 97        |                                                        | N                  | N                 |         |
| 98        |                                                        | N                  | N                 |         |
| 99        |                                                        | N                  | N                 |         |
| 100       |                                                        | N                  | N                 |         |
| 101       |                                                        | N                  | N                 |         |
| 102       |                                                        | N                  | N                 |         |
| 103       |                                                        | N                  | N                 |         |
| 104       |                                                        | N                  | N                 |         |
| 105       |                                                        | N                  | N                 |         |
| 106       |                                                        | N                  | N                 |         |
| 107       |                                                        | N                  | N                 |         |
| 108       |                                                        | N                  | N                 |         |
| 109       |                                                        | N                  | N                 |         |
| 110       |                                                        | N                  | N                 |         |
| 111       |                                                        | N                  | N                 |         |
| 112       |                                                        | N                  | N                 |         |
| 113       |                                                        | N                  | N                 |         |
| 114       |                                                        | N                  | N                 |         |
| 115       |                                                        | N                  | N                 |         |
| 116       |                                                        | N                  | N                 |         |
| 117       |                                                        | N                  | N                 |         |
| 118       |                                                        | N                  | N                 |         |
| 119       |                                                        | N                  | N                 |         |
| 120       |                                                        | N                  | N                 |         |
| 121       |                                                        | N                  | N                 |         |
| 122       |                                                        | N                  | N                 |         |
| 123       |                                                        | N                  | N                 |         |
| 124       |                                                        | N                  | N                 |         |
| 125       |                                                        | N                  | N                 |         |
| 126       |                                                        | N                  | N                 |         |
| 127       |                                                        | N                  | N                 |         |
