use crate::{serial_write, put_pixel, outb, inb, FB_OK, FB_WIDTH, FB_HEIGHT, draw_braille_char};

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

#[inline]
fn get_frame_offset(frame_idx: usize) -> u32 {
    let base = frames::FRAME_OFFSETS_RAW.as_ptr();
    unsafe {
        let ptr = base.add(frame_idx * 4);
        core::ptr::read_unaligned(ptr as *const u32)
    }
}

fn render_frame(frame_idx: usize) {
    let start = get_frame_offset(frame_idx) as usize;
    let end = if frame_idx + 1 < frames::NUM_FRAMES {
        get_frame_offset(frame_idx + 1) as usize
    } else {
        frames::BAD_APPLE_DATA.len()
    };
    
    let data = frames::BAD_APPLE_DATA;
    let mut pos = start;
    let mut cell_idx: usize = 0;
    
    let fb_w = unsafe { FB_WIDTH };
    let fb_h = unsafe { FB_HEIGHT };
    
    let grid_pixel_w = (frames::GRID_W as u64) * 8;
    let grid_pixel_h = (frames::GRID_H as u64) * 16;
    let offset_x = if fb_w > grid_pixel_w { (fb_w - grid_pixel_w) / 2 } else { 0 };
    let offset_y = if fb_h > grid_pixel_h { (fb_h - grid_pixel_h) / 2 } else { 0 };
    
    let max_cells = frames::GRID_W * frames::GRID_H;
    
    while pos + 2 < end && cell_idx < max_cells {
        let ch = ((data[pos] as u16) << 8) | (data[pos + 1] as u16);
        let count = data[pos + 2] as usize;
        pos += 3;
        
        for _ in 0..count {
            let gx = cell_idx % frames::GRID_W;
            let gy = cell_idx / frames::GRID_W;
            
            if gy < frames::GRID_H {
                let c = core::char::from_u32(ch as u32).unwrap_or('\u{2800}');
                draw_braille_char(
                    c,
                    offset_x + (gx as u64) * 8,
                    offset_y + (gy as u64) * 16,
                    0xFF, 0xFF, 0xFF,
                );
            }
            cell_idx += 1;
        }
    }
}

fn clear_screen() {
    let fb_w = unsafe { FB_WIDTH };
    let fb_h = unsafe { FB_HEIGHT };
    for y in 0..fb_h {
        for x in 0..fb_w {
            put_pixel(x, y, 0, 0, 0);
        }
    }
}

fn calibrate_tsc() -> u64 {
    let divisor: u16 = 11932;
    outb(0x43, 0x34);
    outb(0x40, (divisor & 0xFF) as u8);
    outb(0x40, ((divisor >> 8) & 0xFF) as u8);
    
    let mut last_h: u8 = 0xFF;
    loop {
        outb(0x43, 0x00);
        let _l = inb(0x40);
        let h = inb(0x40);
        if h != last_h {
            last_h = h;
            break;
        }
    }
    
    let start_tsc = rdtsc();
    
    loop {
        outb(0x43, 0x00);
        let _l = inb(0x40);
        let h = inb(0x40);
        if h != last_h {
            last_h = h;
            break;
        }
    }
    
    let end_tsc = rdtsc();
    let ticks_per_10ms = end_tsc - start_tsc;
    
    ticks_per_10ms / 10
}

static mut TSC_PER_MS: u64 = 0;

fn delay_ms(ms: u64) {
    unsafe {
        if TSC_PER_MS == 0 {
            for _ in 0..(ms * 100_000) {
                core::hint::spin_loop();
            }
            return;
        }
        let target = TSC_PER_MS * ms;
        let start = rdtsc();
        while rdtsc() - start < target {
            core::hint::spin_loop();
        }
    }
}

pub fn play() {
    if !unsafe { FB_OK } {
        serial_write("BAD_APPLE: No framebuffer available!\n");
        return;
    }
    
    serial_write("BAD_APPLE: Starting playback...\n");
    serial_write("BAD_APPLE: Frames=");
    serial_write_u32(frames::NUM_FRAMES as u32);
    serial_write(" FPS=");
    serial_write_u32(frames::FPS as u32);
    serial_write("\n");
    
    serial_write("BAD_APPLE: Calibrating TSC...\n");
    unsafe {
        TSC_PER_MS = calibrate_tsc();
        serial_write("BAD_APPLE: TSC/ms=");
        serial_write_u64(TSC_PER_MS);
        serial_write("\n");
    }
    
    let frame_delay_ms: u64 = 1000 / frames::FPS;
    
    clear_screen();
    
    serial_write("BAD_APPLE: Playing...\n");
    
    let mut frame_idx: usize = 0;
    
    while frame_idx < frames::NUM_FRAMES {
        render_frame(frame_idx);
        
        delay_ms(frame_delay_ms);
        
        frame_idx += 1;
    }
    
    clear_screen();
    serial_write("BAD_APPLE: Playback complete!\n");
}

fn serial_write_u32(val: u32) {
    if val == 0 {
        crate::serial_write_byte(b'0');
        return;
    }
    let mut buf = [0u8; 10];
    let mut i = 10;
    let mut v = val;
    while v > 0 {
        i -= 1;
        buf[i] = b'0' + (v % 10) as u8;
        v /= 10;
    }
    for j in i..10 {
        crate::serial_write_byte(buf[j]);
    }
}

fn serial_write_u64(val: u64) {
    if val == 0 {
        crate::serial_write_byte(b'0');
        return;
    }
    let mut buf = [0u8; 20];
    let mut i = 20;
    let mut v = val;
    while v > 0 {
        i -= 1;
        buf[i] = b'0' + (v % 10) as u8;
        v /= 10;
    }
    for j in i..20 {
        crate::serial_write_byte(buf[j]);
    }
}