use crate::fb::{self, Color};

mod frames {
    include!("bad_apple_frames.rs");
}

#[inline]
fn rdtsc() -> u64 {
    let lo: u32;
    let hi: u32;
    unsafe {
        core::arch::asm!("rdtsc", out("eax") lo, out("edx") hi);
    }
    ((hi as u64) << 32) | (lo as u64)
}

static mut CUR_FRAME: usize = 0;
static mut LAST_FRAME_TSC: u64 = 0;
static mut TSC_PER_FRAME: u64 = 0;
static mut PLAYING: bool = false;
static mut INITIALIZED: bool = false;
static mut TSC_PER_MS: u64 = 0;

fn calibrate_tsc() -> u64 {
    crate::outb(0x43, 0x34);
    crate::outb(0x40, 0xB0);
    crate::outb(0x40, 0x04);
    
    // Wait for PIT channel 0 to roll over (~1ms at ~11932 Hz divisor)
    let mut last_h: u8 = 0xFF;
    loop {
        crate::outb(0x43, 0x00);
        let _l = crate::inb(0x40);
        let h = crate::inb(0x40);
        if h != last_h { last_h = h; break; }
    }
    
    let start_tsc = rdtsc();
    
    let mut prev_h = last_h;
    let mut ticks = 0u64;
    loop {
        crate::outb(0x43, 0x00);
        let _l = crate::inb(0x40);
        let h = crate::inb(0x40);
        if h != prev_h {
            ticks += 1;
            prev_h = h;
            if ticks >= 119 { break; } // ~10ms
        }
    }
    
    let end_tsc = rdtsc();
    (end_tsc - start_tsc) / 10
}

pub fn start() {
    unsafe {
        if !INITIALIZED {
            TSC_PER_MS = calibrate_tsc();
            if TSC_PER_MS < 1000 {
                TSC_PER_MS = 1_000_000; // fallback ~1GHz
            }
            TSC_PER_FRAME = TSC_PER_MS * 1000 / frames::FPS;
            INITIALIZED = true;
            crate::serial_write("BA: TSC_PER_MS=");
            crate::serial_write_u64_hex(TSC_PER_MS);
            crate::serial_write(" TSC_PER_FRAME=");
            crate::serial_write_u64_hex(TSC_PER_FRAME);
            crate::serial_write("\n");
        }
        CUR_FRAME = 0;
        LAST_FRAME_TSC = rdtsc();
        PLAYING = true;
        crate::serial_write("BA: START playback, PLAYING=true\n");
    }
}

pub fn stop() {
    crate::serial_write("BA: STOP playback\n");
    unsafe { PLAYING = false; }
}

pub fn is_playing() -> bool {
    unsafe { PLAYING }
}

pub fn toggle() {
    if is_playing() { stop(); } else { start(); }
}

pub fn grid_w() -> usize { frames::GRID_W }
pub fn grid_h() -> usize { frames::GRID_H }

#[inline]
fn get_frame_offset(frame_idx: usize) -> u32 {
    let base = frames::FRAME_OFFSETS_RAW.as_ptr();
    unsafe {
        let ptr = base.add(frame_idx * 4);
        core::ptr::read_unaligned(ptr as *const u32)
    }
}

fn render_frame_to(x: i64, y: i64, w: i64, h: i64) {
    unsafe {
        if CUR_FRAME >= frames::NUM_FRAMES {
            PLAYING = false;
            return;
        }
        
        // Clear window content area (clipped by fill_rect)
        fb::fill_rect(x, y, w, h, Color::BLACK);
        
        let frame_idx = CUR_FRAME;
        let start = get_frame_offset(frame_idx) as usize;
        let end = if frame_idx + 1 < frames::NUM_FRAMES {
            get_frame_offset(frame_idx + 1) as usize
        } else {
            frames::BAD_APPLE_DATA.len()
        };
        
        let data = frames::BAD_APPLE_DATA;
        let mut pos = start;
        let mut cell_idx: usize = 0;
        
        // Calculate braille grid size
        let grid_pixel_w = (frames::GRID_W as i64) * 8;
        let grid_pixel_h = (frames::GRID_H as i64) * 16;
        
        // Offset to center within window content area
        let offset_x = if w > grid_pixel_w { x + (w - grid_pixel_w) / 2 } else { x };
        let offset_y = if h > grid_pixel_h { y + (h - grid_pixel_h) / 2 } else { y };
        
        // Clip bounds: don't render outside the window content area
        let clip_x0 = x;
        let clip_y0 = y;
        let clip_x1 = x + w;
        let clip_y1 = y + h;
        
        let max_cells = frames::GRID_W * frames::GRID_H;
        
        while pos + 2 < end && cell_idx < max_cells {
            let ch = ((data[pos] as u16) << 8) | (data[pos + 1] as u16);
            let count = data[pos + 2] as usize;
            pos += 3;
            
            for _ in 0..count {
                let gx = cell_idx % frames::GRID_W;
                let gy = cell_idx / frames::GRID_W;
                
                if gy < frames::GRID_H {
                    let px = offset_x + (gx as i64) * 8;
                    let py = offset_y + (gy as i64) * 16;
                    
                    // Skip cells entirely outside window bounds
                    if px + 8 > clip_x0 && px < clip_x1 && py + 16 > clip_y0 && py < clip_y1 {
                        let c = core::char::from_u32(ch as u32).unwrap_or('\u{2800}');
                        fb::draw_braille_char(c, px, py, Color::WHITE);
                    }
                }
                cell_idx += 1;
            }
        }
    }
}

/// Call this each frame from the desktop loop to advance playback.
/// Returns true if still playing, false if done.
pub fn update_frame(x: i64, y: i64, w: i64, h: i64) -> bool {
    unsafe {
        if !PLAYING { return false; }
        
        let now = rdtsc();
        let elapsed = now.saturating_sub(LAST_FRAME_TSC);
        
        if elapsed >= TSC_PER_FRAME {
            render_frame_to(x, y, w, h);
            CUR_FRAME += 1;
            LAST_FRAME_TSC = now;
            
            if CUR_FRAME >= frames::NUM_FRAMES {
                PLAYING = false;
                return false;
            }
            return true;
        }
        
        // Even if not time for next frame, render current frame on first call
        if CUR_FRAME == 0 {
            render_frame_to(x, y, w, h);
            CUR_FRAME += 1;
            LAST_FRAME_TSC = now;
            return true;
        }
        
        return true;
    }
}

/// Blocking playback (standalone mode)
pub fn play() {
    start();
    unsafe {
        while PLAYING {
            let now = rdtsc();
            let elapsed = now.saturating_sub(LAST_FRAME_TSC);
            if elapsed >= TSC_PER_FRAME {
                // Render fullscreen
                let fb_w = fb::width() as i64;
                let fb_h = fb::height() as i64;
                fb::fill_rect(0, 0, fb_w, fb_h, Color::BLACK);
                render_frame_to(0, 0, fb_w, fb_h);
                CUR_FRAME += 1;
                LAST_FRAME_TSC = now;
                if CUR_FRAME >= frames::NUM_FRAMES {
                    PLAYING = false;
                }
            } else {
                core::hint::spin_loop();
            }
        }
    }
    fb::clear_screen(Color::BLACK);
}