use coreaudio_sys::SInt32;

pub const SAMPLE_BUFFER_SENDER_CAPACITY: usize = 5;
pub const AUDIO_MESSAGE_SENDER_CAPACITY: usize = 10;
/// Capacity 1 makes the channel a coalescing flag: a full channel means a rescan is already pending.
pub const DEVICE_RESCAN_CHANNEL_CAPACITY: usize = 1;
pub const STEREO_CHANNEL_COUNT: u32 = 2;
pub const STEREO_SAMPLE_BUFFER_COUNT: u32 = 3;
pub const USER_CHANNEL_TO_CHANNEL_INDEX_OFFSET: i32 = 1;
pub const COREAUDIO_DEVICE_LIST_UPDATE_REST_PERIOD_IN_MS: u64 = 100;
pub const OSSSTATUS_NO_ERROR: SInt32 = 0;
pub const BUFFER_DROP_OUT_LOGGER: u64 = 2; // 2^31 - 256 = 2147483392, the max value with low byte zero.
