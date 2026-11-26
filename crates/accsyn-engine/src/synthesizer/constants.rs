// MIDI Constants
pub const NORMAL_TO_BOOL_SWITCH_ON_VALUE: f32 = 0.5;
pub const MIDI_VALUE_TO_BOOL_SWITCH_ON_VALUE: u8 = 64;
pub const PITCH_BEND_AMOUNT_ZERO_POINT: u16 = 8192;
pub const PITCH_BEND_AMOUNT_MAX_VALUE: u16 = 16383;
pub const MIN_PITCH_BEND_RANGE: u16 = 2;
pub const MAX_PITCH_BEND_RANGE: u16 = 12;
pub const MAX_MIDI_KEY_VELOCITY: f32 = 1.0;
pub const MIDI_CLOCK_OFF_BPM_VALUE: u16 = 0;

// Envelope Constants
pub const ENVELOPE_INDEX_AMP: i32 = 0;
pub const ENVELOPE_INDEX_FILTER: i32 = 1;
pub const ENVELOPE_INDEX_ENVELOPE1: i32 = 2;
pub const ENVELOPE_INDEX_ENVELOPE2: i32 = 3;

// LFO Constants
pub const LFO_INDEX_VIBRATO: i32 = 0;
pub const LFO_INDEX_LFO1: i32 = 1;
pub const LFO_INDEX_LFO2: i32 = 2;

// Audio Constants
pub const SAMPLE_PRODUCER_LOOP_SLEEP_DURATION_MICROSECONDS: u64 = 100;

// MISC Constants
pub const SYNTHESIZER_MESSAGE_SENDER_CAPACITY: usize = 10;
pub const MAX_PATCH_NAME_LENGTH: usize = 24;
pub const MAX_PATCH_FILE_SIZE: u64 = 10_240;

// Patch Save Status Messages
pub const PATCH_SAVE_SUCCESS: &str = "Patch saved successfully!";
pub const PATCH_SAVE_ALREADY_EXISTS: &str = "Patch name already exists!";
pub const PATCH_SAVE_FAILURE: &str = "Failed to save patch!";
pub const PATCH_DELETE_SUCCESS: &str = "Patch deleted successfully!";
pub const PATCH_DELETE_FILE_DOES_NOT_EXIST: &str = "Invalid patch, file does not exist!";
pub const PATCH_DELETE_FAILURE: &str = "Failed to delete patch!";
pub const SYSTEM_PATCH_INIT_PARAMETERS: &str = SYSTEM_PATCHES[0].1;
pub const SYSTEM_PATCHES: &[(&str, &str)] = &[
    ("Init*", include_str!("patches/init.toml")),
    (
        "A Slightly Warmer FM*",
        include_str!("patches/a-slightly-warmer-fm.toml"),
    ),
    ("Acid Squelch*", include_str!("patches/acid-squelch.toml")),
    ("Acid Time*", include_str!("patches/acid-time.toml")),
    (
        "Ancient Tape Keys*",
        include_str!("patches/ancient-tape-keys.toml"),
    ),
    (
        "Alien Invasion*",
        include_str!("patches/alien-invasion.toml"),
    ),
    (
        "Analog Nostalgia*",
        include_str!("patches/analog-nostalgia.toml"),
    ),
    ("Bass Erosion*", include_str!("patches/bass-erosion.toml")),
    (
        "Big Unison Bass*",
        include_str!("patches/big-unison-bass.toml"),
    ),
    ("Bright Lead*", include_str!("patches/bright-lead.toml")),
    ("Buzz Brass*", include_str!("patches/buzz-brass.toml")),
    (
        "Canada Mod Keys*",
        include_str!("patches/canada-mod-keys.toml"),
    ),
    ("Celestial Pad*", include_str!("patches/celestial-pad.toml")),
    ("Chorus Organ*", include_str!("patches/chorus-organ.toml")),
    ("Deep Bass*", include_str!("patches/deep-bass.toml")),
    (
        "Degraded Phase Lead*",
        include_str!("patches/degraded-phase-lead.toml"),
    ),
    (
        "Digital Breakdown Sequence*",
        include_str!("patches/digital-breakdown-sequence.toml"),
    ),
    (
        "Dirty Bass Echo*",
        include_str!("patches/dirty-bass-echo.toml"),
    ),
    ("Dirty FM*", include_str!("patches/dirty-fm.toml")),
    ("Drifting Pad*", include_str!("patches/drifting-pad.toml")),
    (
        "Dusty Mod Lead*",
        include_str!("patches/dusty-mod-lead.toml"),
    ),
    (
        "Electric Metallic Lead*",
        include_str!("patches/electric-metallic-lead.toml"),
    ),
    (
        "Electric Piano*",
        include_str!("patches/electric-piano.toml"),
    ),
    ("FM Bells*", include_str!("patches/fm-bells.toml")),
    ("FM Organ Lead*", include_str!("patches/fm-organ-lead.toml")),
    (
        "Funk Horn Lead*",
        include_str!("patches/funk-horn-lead.toml"),
    ),
    (
        "Fuzz Drift Bass*",
        include_str!("patches/fuzz-drift-bass.toml"),
    ),
    (
        "Guys I Thing I Broke It*",
        include_str!("patches/guys-I-think-I-Broke-It.toml"),
    ),
    (
        "Hard Bass Pulse*",
        include_str!("patches/hard-bass-pulse.toml"),
    ),
    ("House Hits*", include_str!("patches/house-hits.toml")),
    ("Kick (Long)*", include_str!("patches/kick-long.toml")),
    ("Kick (Short)*", include_str!("patches/kick-short.toml")),
    (
        "minor 7 Noise Arp*",
        include_str!("patches/m7-noise-arp.toml"),
    ),
    ("minor 7 Pad*", include_str!("patches/m7-pad.toml")),
    (
        "Major 6 Bounce*",
        include_str!("patches/major-6-bounce.toml"),
    ),
    (
        "Modulated Bass*",
        include_str!("patches/modulated-bass.toml"),
    ),
    (
        "Noisecore Drone*",
        include_str!("patches/noisecore-drone.toml"),
    ),
    ("On*", include_str!("patches/on.toml")),
    ("Phase Bass*", include_str!("patches/phase-bass.toml")),
    (
        "Phase Distortion Bass*",
        include_str!("patches/phase-distortion-bass.toml"),
    ),
    (
        "Phase Mod Bass Pulse*",
        include_str!("patches/phase-mod-bass-pulse.toml"),
    ),
    ("Plucky Bass*", include_str!("patches/plucky-bass.toml")),
    ("Plucky Keys*", include_str!("patches/plucky-keys.toml")),
    (
        "Plucky PD Bass*",
        include_str!("patches/plucky-pd-bass.toml"),
    ),
    ("Power Chords*", include_str!("patches/power-chords.toml")),
    ("PWM Mod Pad*", include_str!("patches/pwm-mod-pad.toml")),
    ("Rave Chord*", include_str!("patches/rave-chord.toml")),
    ("Reese Bass*", include_str!("patches/reese-bass.toml")),
    (
        "Resonant RingMod Lead*",
        include_str!("patches/resonant-ringmod-lead.toml"),
    ),
    (
        "Reverse Bass Swells*",
        include_str!("patches/reverse-bass-swells.toml"),
    ),
    (
        "Reverse Pulse Lead*",
        include_str!("patches/reverse-pulse-lead.toml"),
    ),
    ("Sci-Fi*", include_str!("patches/sci-fi.toml")),
    (
        "Shred Auto-Arp*",
        include_str!("patches/shred-auto-arp.toml"),
    ),
    ("Singing Bowls*", include_str!("patches/singing-bowls.toml")),
    (
        "Supersaw 5ths Repeater*",
        include_str!("patches/supersaw-5ths-repeater.toml"),
    ),
    (
        "Supersaw Swirl*",
        include_str!("patches/supersaw-swirl.toml"),
    ),
    (
        "Triangles and Claves*",
        include_str!("patches/triangles-and-claves.toml"),
    ),
    ("Turbulent Sub*", include_str!("patches/turbulent-sub.toml")),
    (
        "Wah Swell Pulse Lead*",
        include_str!("patches/wah-swell-sulse-lead.toml"),
    ),
    (
        "Wandering Saws*",
        include_str!("patches/wandering-saws.toml"),
    ),
    ("WIP Bass*", include_str!("patches/wip-bass.toml")),
];
