# Signal Flow

How a note travels through AccSyn, from MIDI in to audio out. AccSyn is
monophonic, so there is a single signal path — no voice allocation. Note that
the oscillator mixer comes *before* the amplifier and filter.

Click the diagram to open it full size.

[![Block diagram of the Accidental Synthesizer signal path, from the virtual and
hardware MIDI inputs, through the four oscillators, per-oscillator boost,
oscillator mixer, amplifier and filter, then the fifteen effects in order, to
the output mixer, output high-pass filter, output soft clipper, and audio
device. A modulation sources
block feeds a mod matrix, which routes one source to each of the oscillator,
amplifier and filter destinations. An internal clock block feeds the modulation
sources, for the LFOs' clock sync.](images/signal-flow.svg)](images/signal-flow.svg)

The effects are laid out in the same three rows as the [Effects
tab](./controls.md#effects-tab), and they process in that order — left to right,
top to bottom. For what each control does, see [Controls](./controls.md).

## Modulation

Modulation is shown as dashed lines on the right of the diagram. The *Modulation Sources* block gathers everything that can drive a
destination: Velocity, Mod Wheel and Aftertouch from MIDI, and the Vibrato LFO, LFO 1, LFO 2 and the Amp, Filter, Envelope 1 and Envelope 2
envelopes. The *Mod Matrix* picks one source for each destination, and each destination is shown with an arrow to the block it modulates. The
oscillator destinations (Vibrato, Pitch Mod, PWM / Shape and Clipper Boost) apply to all four oscillators.

The *Internal Clock* block sets the tempo for the LFOs' Clock Sync. With **Midi Clock** turned on in the
[Clock Settings](./settings-menu.md#clock-settings), the LFOs follow the MIDI clock arriving with the other MIDI messages instead.

Velocity also feeds the amplifier directly. See the [Mod Matrix tab](./controls.md#mod-matrix-tab) for the controls and default routes.
