use crate::font;

static mut FB_ADDR: u64 = 0;
static mut FB_WIDTH: u64 = 0;
static mut FB_HEIGHT: u64 = 0;
static mut FB_PITCH: u64 = 0;
static mut FB_BPP: u16 = 0;
static mut FB_OK: bool = false;
static mut CLIP_X: i64 = 0;
static mut CLIP_Y: i64 = 0;
static mut CLIP_W: i64 = 0x7FFFFFFF;
static mut CLIP_H: i64 = 0x7FFFFFFF;

pub fn init(addr: u64, width: u64, height: u64, pitch: u64, bpp: u16) {
    unsafe {
        FB_ADDR = addr;
        FB_WIDTH = width;
        FB_HEIGHT = height;
        FB_PITCH = pitch;
        FB_BPP = bpp;
        FB_OK = true;
    }
}

pub fn width() -> u64 { unsafe { FB_WIDTH } }
pub fn height() -> u64 { unsafe { FB_HEIGHT } }
pub fn is_ok() -> bool { unsafe { FB_OK } }

#[derive(Clone, Copy)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const fn new(r: u8, g: u8, b: u8) -> Self { Self { r, g, b } }
    pub const BLACK: Color = Color::new(0, 0, 0);
    pub const WHITE: Color = Color::new(255, 255, 255);
    pub const RED: Color = Color::new(200, 50, 50);
    pub const GREEN: Color = Color::new(50, 200, 50);
    pub const BLUE: Color = Color::new(50, 50, 200);
    pub const GRAY: Color = Color::new(128, 128, 128);
    pub const DARK_GRAY: Color = Color::new(60, 60, 60);
    pub const LIGHT_GRAY: Color = Color::new(200, 200, 200);
    pub const CYAN: Color = Color::new(0, 200, 200);
    pub const YELLOW: Color = Color::new(200, 200, 0);
    pub const MAGENTA: Color = Color::new(200, 0, 200);
    pub const DARK_BLUE: Color = Color::new(20, 30, 80);
    pub const NAVY: Color = Color::new(0, 0, 100);
    pub const DARK_CYAN: Color = Color::new(0, 80, 80);
    pub const ORANGE: Color = Color::new(220, 130, 30);
    pub const TRANSPARENT: Color = Color::new(0, 0, 0);
}

pub fn put_pixel(x: i64, y: i64, color: Color) {
    unsafe {
        if !FB_OK { return; }
        if x < 0 || y < 0 || x as u64 >= FB_WIDTH || y as u64 >= FB_HEIGHT { return; }
        let bytes_per_pixel = (FB_BPP as u64) / 8;
        let offset = (y as u64) * FB_PITCH + (x as u64) * bytes_per_pixel;
        let pixel = (FB_ADDR as *mut u8).add(offset as usize);
        core::ptr::write_volatile(pixel, color.b);
        core::ptr::write_volatile(pixel.add(1), color.g);
        core::ptr::write_volatile(pixel.add(2), color.r);
        if bytes_per_pixel >= 4 {
            core::ptr::write_volatile(pixel.add(3), 0);
        }
    }
}

pub fn get_pixel(x: i64, y: i64) -> Color {
    unsafe {
        if !FB_OK { return Color::BLACK; }
        if x < 0 || y < 0 || x as u64 >= FB_WIDTH || y as u64 >= FB_HEIGHT { return Color::BLACK; }
        let bytes_per_pixel = (FB_BPP as u64) / 8;
        let offset = (y as u64) * FB_PITCH + (x as u64) * bytes_per_pixel;
        let pixel = (FB_ADDR as *const u8).add(offset as usize);
        let b = core::ptr::read_volatile(pixel);
        let g = core::ptr::read_volatile(pixel.add(1));
        let r = core::ptr::read_volatile(pixel.add(2));
        Color::new(r, g, b)
    }
}

pub fn fill_rect(x: i64, y: i64, w: i64, h: i64, color: Color) {
    unsafe {
        if !FB_OK { return; }
        let fb_w = FB_WIDTH as i64;
        let fb_h = FB_HEIGHT as i64;
        // Clip
        let mut x0 = x;
        let mut y0 = y;
        let mut x1 = x + w;
        let mut y1 = y + h;
        if x0 < 0 { x0 = 0; }
        if y0 < 0 { y0 = 0; }
        if x1 > fb_w { x1 = fb_w; }
        if y1 > fb_h { y1 = fb_h; }
        if x0 >= x1 || y0 >= y1 { return; }
        let bytes_per_pixel = (FB_BPP as u64) / 8;
        let row_bytes = ((x1 - x0) as u64) * bytes_per_pixel;
        let bgra = [color.b, color.g, color.r, 0u8];
        for dy in y0..y1 {
            let offset = (dy as u64) * FB_PITCH + (x0 as u64) * bytes_per_pixel;
            let mut dst = (FB_ADDR as *mut u8).add(offset as usize);
            let mut remaining = row_bytes as usize;
            // Write pixel by pixel but directly, skipping per-pixel bounds checks
            while remaining >= 4 {
                core::ptr::copy_nonoverlapping(bgra.as_ptr(), dst, 4);
                dst = dst.add(4);
                remaining -= 4;
            }
            for i in 0..remaining {
                core::ptr::write_volatile(dst.add(i), bgra[i]);
            }
        }
    }
}

pub fn draw_rect(x: i64, y: i64, w: i64, h: i64, color: Color) {
    for i in 0..w {
        put_pixel(x + i, y, color);
        put_pixel(x + i, y + h - 1, color);
    }
    for i in 0..h {
        put_pixel(x, y + i, color);
        put_pixel(x + w - 1, y + i, color);
    }
}

pub fn draw_hline(x: i64, y: i64, len: i64, color: Color) {
    for i in 0..len {
        put_pixel(x + i, y, color);
    }
}

pub fn draw_vline(x: i64, y: i64, len: i64, color: Color) {
    for i in 0..len {
        put_pixel(x, y + i, color);
    }
}

pub fn draw_char(c: char, px: i64, py: i64, fg: Color, bg: Option<Color>) {
    let glyph = font::get_char_glyph(c);
    for row in 0..16i64 {
        let bits = glyph[row as usize];
        for col in 0..8i64 {
            if bits & (0x80 >> col as u8) != 0 {
                put_pixel(px + col, py + row, fg);
            } else if let Some(bg_color) = bg {
                put_pixel(px + col, py + row, bg_color);
            }
        }
    }
}

pub fn draw_char_scaled(c: char, px: i64, py: i64, fg: Color, bg: Option<Color>, scale: i64) {
    let glyph = font::get_char_glyph(c);
    for row in 0..16i64 {
        let bits = glyph[row as usize];
        for col in 0..8i64 {
            let color = if bits & (0x80 >> col as u8) != 0 { Some(fg) } else { bg };
            if let Some(c) = color {
                for sy in 0..scale {
                    for sx in 0..scale {
                        put_pixel(px + col * scale + sx, py + row * scale + sy, c);
                    }
                }
            }
        }
    }
}

pub fn draw_text(text: &str, x: i64, y: i64, fg: Color, bg: Option<Color>) -> (i64, i64) {
    let mut cx = x;
    let mut cy = y;
    for c in text.chars() {
        if c == '\n' {
            cx = x;
            cy += font::FONT_HEIGHT as i64;
        } else {
            draw_char(c, cx, cy, fg, bg);
            cx += font::FONT_WIDTH as i64;
        }
    }
    (cx, cy)
}

pub fn text_width(text: &str) -> i64 {
    let mut max_w = 0i64;
    let mut cur_w = 0i64;
    for c in text.chars() {
        if c == '\n' {
            if cur_w > max_w { max_w = cur_w; }
            cur_w = 0;
        } else {
            cur_w += font::FONT_WIDTH as i64;
        }
    }
    if cur_w > max_w { max_w = cur_w; }
    max_w
}

pub fn put_pixel_raw(x: i64, y: i64, color: u32) {
    unsafe {
        if !FB_OK { return; }
        if x < 0 || y < 0 || x as u64 >= FB_WIDTH || y as u64 >= FB_HEIGHT { return; }
        let bytes_per_pixel = (FB_BPP as u64) / 8;
        let offset = (y as u64) * FB_PITCH + (x as u64) * bytes_per_pixel;
        let pixel = (FB_ADDR as *mut u32).add(offset as usize / 4);
        core::ptr::write_volatile(pixel, color);
    }
}

pub fn get_pixel_raw(x: i64, y: i64) -> u32 {
    unsafe {
        if !FB_OK { return 0; }
        if x < 0 || y < 0 || x as u64 >= FB_WIDTH || y as u64 >= FB_HEIGHT { return 0; }
        let bytes_per_pixel = (FB_BPP as u64) / 8;
        let offset = (y as u64) * FB_PITCH + (x as u64) * bytes_per_pixel;
        let pixel = (FB_ADDR as *const u32).add(offset as usize / 4);
        core::ptr::read_volatile(pixel)
    }
}

pub fn clear_screen(color: Color) {
    let w = unsafe { FB_WIDTH } as i64;
    let h = unsafe { FB_HEIGHT } as i64;
    fill_rect(0, 0, w, h, color);
}

pub fn draw_braille_char(c: char, px: i64, py: i64, color: Color) {
    let cp = c as u32;
    if cp < 0x2800 || cp > 0x28FF { return; }
    let p = (cp - 0x2800) as u8;
    if p == 0 { return; }
    let bits: [(u8, i64, i64); 8] = [
        (0x01, 0, 0), (0x02, 0, 1), (0x04, 0, 2), (0x08, 1, 0),
        (0x10, 1, 1), (0x20, 1, 2), (0x40, 0, 3), (0x80, 1, 3),
    ];
    for &(bit, col, row) in &bits {
        if p & bit != 0 {
            let x0 = if col == 0 { 0 } else { 5 };
            let y0 = row * 4;
            for dy in 0..4i64 {
                for dx in 0..3i64 {
                    put_pixel(px + x0 + dx, py + y0 + dy, color);
                }
            }
        }
    }
}