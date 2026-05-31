pub const GRID_W: usize = 80;
pub const GRID_H: usize = 30;
pub const NUM_FRAMES: usize = 3286;
pub const FPS: u64 = 15;

pub static BAD_APPLE_DATA: &[u8] = include_bytes!("../bad_apple.bin");

pub static FRAME_OFFSETS_RAW: &[u8] = include_bytes!("../bad_apple_offsets.bin");