# Settings Menu

## Audio Settings

| Setting | Description |
|---------|-------------|
| **Output Device** | The audio output device AccSyn will use. Changes take effect immediately. |
| **Left Channel** | Which output channel carries the left stereo signal. |
| **Right Channel** | Which output channel carries the right stereo signal. |
| **Sample Rate** | Audio sample rate in Hz. Higher rates give more high-frequency headroom at the cost of CPU. |
| **Buffer Size** | Audio buffer size in samples. Smaller buffers reduce latency; larger buffers reduce the risk of dropouts. |

To record AccSyn in your DAW either send it through audio loopback software or do what I do and assign it to a stereo pair of output channels on your audio interface and patch them back to a stereo pair of input channels. Then you can treat AccSyn like a hardware synth and route it through outboard effects, a mixer, or what ever else you do with your synths.

## MIDI Settings

| Setting | Description |
|---------|-------------|
| **Input Port** | The MIDI input device AccSyn listens to. AccSyn also creates a virtual port named **AccSyn MIDI Input** that is always available. MIDI devices can be changed at any time without restarting. |
| **Synth Channel** | The primary MIDI channel AccSyn responds to. Defaults to Omni (all channels). Set to a specific channel (1–16) to ignore messages on other channels. The Input port and the Virtual Port share the same channel setting. |
| **Effects Channel** | The MIDI channel AccSyn responds to. Defaults to None which makes the effects controlable only from the UI. Set to a specific channel (1–16) to ignore messages on other channels. When conflicts arise between the Synth Channel the effects Channel, the Synth Channel wins and effects midi control is not accessable. The Input port and the Virtual Port share the same channel setting. |

To prevent needing to use MIDI loop back software to connect to AccSyn from you DAW you can simply point it at the AccSyn virtual port. This port is available no matter what you have chosen for the Input port. The two can also be used simultaneously if you wanted to say send notes to one and CC or clock to the other. 

## Clock Settings

AccSyn has an internal clock that drives clock synced LFOs, so they work without any MIDI clock source. You can also slave them to an external MIDI clock.

| Setting | Description |
|---------|-------------|
| **Midi Clock** | Off (the default) uses the internal clock. On uses incoming MIDI clock from the chosen Input port or the virtual port, and the internal clock is ignored. |
| **Internal Clock BPM** | The internal clock's tempo, from 20 to 400 BPM. Defaults to 155. Disabled while **Midi Clock** is on. |

The **BPM** display in the header always shows the tempo of the active clock source. When MIDI clock is the source it shows **Off** until clock messages arrive, and again after a MIDI Stop or System Reset message.

Changing the source or the internal BPM immediately retunes every clock synced LFO. The clock settings are live state and, like the rest of the settings menu, are not saved in patches.

## Synth Options

### _Polarity_
This option swaps the polarity of the waveform the synth outputs. It is a simple polarity inversion at the very end of the signal chain. The change will not be audible unless you are getting some kind of interference with another signal's phase/polarity.

If you find that you are getting some kind of cancelation or destructive interference, say with a bass patch and your kick, you can try swapping the polarity. It shouldn't be needed most of the time but if you aren't using a DAW where you can do the polarity swap this might come in handy in certain circumstances.

### _Output Soft Clipping_
To protect your hearing, not to mention your monitors, there is soft clipping added to the output after the final output mixer level control. It 
is on by default.

This should remain transparent until very high levels. If you do notice it or if you want to exceed 0dbfs then you can use this to disable it.

## User Patches

In this section you are able to save the current state of the Synth And Effects controls as a user patch. You can also delete previously saved patches. See the [Patch Format](./patch-format.md) section for full details on patches.

### _Save a Patch_

This allows you to save the current state of the Synth and Effects tabs. The settings menu state is not saved in patches. Files will be saved using the name provided. Patch names can be a maximum of 24 characters long. The patch name is used for the file name so some character restrictions apply. Names can include upper and lower case letters (including some accented characters), spaces, numbers, as well as most special characters.

### _Delete a Patch_

Choose the patch to be deleted and press delete. `WARNING!: This CAN NOT be undone.`
