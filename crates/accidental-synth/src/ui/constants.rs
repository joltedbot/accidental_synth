pub const AUDIO_DEVICE_CHANNEL_NULL_VALUE: i32 = -1;
pub const AUDIO_DEVICE_CHANNEL_INDEX_TO_NAME_OFFSET: u16 = 1;
pub const DEFAULT_FINE_TUNE_NORMAL_VALUE: f32 = 0.5;
pub const MONO_CHANNEL_COUNT: u16 = 1;
pub const MIDI_CHANNEL_LIST: [&str; 17] = [
    "Omni", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16",
];
pub const EFFECTS_MIDI_CHANNEL_LIST: [&str; 17] = [
    "None", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16",
];

pub const MAX_PHASE_VALUE: f32 = 360.0;
pub const MIDI_SCREEN_TOTAL_SLOTS: usize = 4;
pub const MANUAL_URL: &str = "https://accidental-synth-d0d73b.gitlab.io/";
pub const GIT_REPO_URL: &str = "https://gitlab.com/joltedbot-public/accidental-synth";
pub const MIDI_IMPLEMENTATION_CHART_URL: &str =
    "https://accidental-synth-d0d73b.gitlab.io/midi-implementation.html";
