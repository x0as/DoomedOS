#![no_std]
#![no_main]

use core::panic::PanicInfo;

mod font;
mod fb;
mod input;
mod desktop;
mod bad_apple;

const LIMINE_COMMON_MAGIC: u64 = 0xc7b1dd30df4c8b88;
const LIMINE_COMMON_MAGIC2: u64 = 0x0a82e883a194f07b;

#[repr(C, packed)]
struct LimineId {
    magic: [u64; 2],
    id: [u64; 2],
}

#[repr(C, packed)]
struct LimineBaseRevision {
    id: LimineId,
    revision: u64,
    response: u64,
}

#[used]
#[link_section = ".limine_requests"]
static LIMINE_BASE_REVISION: LimineBaseRevision = LimineBaseRevision {
    id: LimineId {
        magic: [LIMINE_COMMON_MAGIC, LIMINE_COMMON_MAGIC2],
        id: [0xf9562b2d5c95a6c8, 0x6a3fa5209de01535],
    },
    revision: 0,
    response: 0,
};

#[repr(C, packed)]
struct LimineFramebuffer {
    address: u64,
    width: u64,
    height: u64,
    pitch: u64,
    bpp: u16,
    memory_model: u8,
    red_mask_size: u8,
    red_mask_shift: u8,
    green_mask_size: u8,
    green_mask_shift: u8,
    blue_mask_size: u8,
    blue_mask_shift: u8,
}

#[repr(C, packed)]
struct LimineFramebufferResponse {
    revision: u64,
    framebuffer_count: u64,
    framebuffers: u64,
}

#[repr(C, packed)]
struct LimineFramebufferRequest {
    id: LimineId,
    revision: u64,
    response: u64,
}

#[used]
#[link_section = ".limine_requests"]
static LIMINE_FRAMEBUFFER_REQUEST: LimineFramebufferRequest = LimineFramebufferRequest {
    id: LimineId {
        magic: [LIMINE_COMMON_MAGIC, LIMINE_COMMON_MAGIC2],
        id: [0x9d5827dcd881dd75, 0xa3148604f6fab11b],
    },
    revision: 0,
    response: 0,
};

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    serial_write("KERNEL PANIC!\n");
    loop {}
}

pub fn outb(port: u16, val: u8) {
    unsafe {
        core::arch::asm!("out dx, al", in("dx") port, in("al") val, options(nomem, nostack));
    }
}

pub fn inb(port: u16) -> u8 {
    unsafe {
        let val: u8;
        core::arch::asm!("in al, dx", in("dx") port, out("al") val, options(nomem, nostack));
        val
    }
}

pub fn serial_init() {
    outb(0x3F9, 0x00);
    outb(0x3FB, 0x80);
    outb(0x3F8, 0x01);
    outb(0x3F9, 0x00);
    outb(0x3FB, 0x03);
    outb(0x3FA, 0xC7);
    outb(0x3FC, 0x0B);
}

pub fn serial_write_byte(byte: u8) {
    while (inb(0x3FD) & 0x20) == 0 {}
    outb(0x3F8, byte);
}

pub fn serial_write(s: &str) {
    for byte in s.bytes() {
        serial_write_byte(byte);
    }
}

pub fn serial_write_u64_hex(val: u64) {
    serial_write("0x");
    let mut started = false;
    for i in (0..16).rev() {
        let nibble = ((val >> (i * 4)) & 0xF) as u8;
        if nibble != 0 || started || i == 0 {
            started = true;
            let c = if nibble < 10 { b'0' + nibble } else { b'a' + nibble - 10 };
            serial_write_byte(c);
        }
    }
}

fn init_framebuffer() -> bool {
    unsafe {
        serial_write("FB: Checking framebuffer request...\n");
        let resp_ptr = LIMINE_FRAMEBUFFER_REQUEST.response;

        if resp_ptr == 0 {
            serial_write("FB: ERROR - response is NULL!\n");
            return false;
        }

        let fb_resp = &*(resp_ptr as *const LimineFramebufferResponse);

        if fb_resp.framebuffer_count == 0 {
            serial_write("FB: ERROR - no framebuffers!\n");
            return false;
        }

        let fb_ptr_addr = fb_resp.framebuffers as *const u64;
        let fb_ptr = core::ptr::read_unaligned(fb_ptr_addr);
        let fb = &*(fb_ptr as *const LimineFramebuffer);

        serial_write("FB: address = ");
        serial_write_u64_hex(fb.address);
        serial_write("\nFB: width = ");
        serial_write_u64_hex(fb.width);
        serial_write("\nFB: height = ");
        serial_write_u64_hex(fb.height);
        serial_write("\n");

        fb::init(fb.address, fb.width, fb.height, fb.pitch, fb.bpp);
        true
    }
}

fn show_blackhole_art() {
    let art = include_str!("blackhole_art.txt");
    let sw = fb::width() as i64;
    let sh = fb::height() as i64;
    
    fb::clear_screen(fb::Color::BLACK);
    
    // Calculate art dimensions (braille chars are ~8px wide, ~16px tall)
    let lines: &str = art;
    let mut line_count = 0i64;
    let mut max_cols = 0i64;
    let mut cur_cols = 0i64;
    for c in lines.chars() {
        if c == '\n' {
            line_count += 1;
            if cur_cols > max_cols { max_cols = cur_cols; }
            cur_cols = 0;
        } else {
            cur_cols += 1;
        }
    }
    if cur_cols > 0 { line_count += 1; if cur_cols > max_cols { max_cols = cur_cols; } }
    
    let art_w = max_cols * 8;
    let art_h = line_count * 16;
    // Position art vertically centered in upper half
    let mut start_y = (sh / 2 - art_h) / 2 + 10;
    if start_y < 10 { start_y = 10; }
    
    // Draw "D" to the left of the blackhole, then art, then "omedOS" to the right
    // Create "D" + art + "omedOS" inline
    let text_scale = 2i64;
    // Scaled char width: 8px * scale
    let prefix_w = 8 * text_scale; // "D" scaled = 16px
    let suffix_w = 6 * 8 * text_scale; // "omedOS" scaled = 96px (6 chars * 16px each)
    // Total width: prefix + art + suffix
    let total_w = prefix_w + art_w + suffix_w;
    let total_start_x = (sw - total_w) / 2;
    
    // Draw "D" vertically centered with the art, scaled 2x and white
    let text_h = 16 * text_scale; // scaled text height
    let prefix_x = total_start_x;
    let prefix_y = start_y + (art_h - text_h) / 2;
    fb::draw_char_scaled('D', prefix_x, prefix_y, fb::Color::WHITE, None, text_scale);
    
    // Draw the blackhole art
    let art_start_x = total_start_x + prefix_w;
    let mut cx = art_start_x;
    let mut cy = start_y;
    for c in lines.chars() {
        if c == '\n' {
            cx = art_start_x;
            cy += 16;
        } else {
            fb::draw_braille_char(c, cx, cy, fb::Color::new(80, 40, 120));
            cx += 8;
        }
    }
    
    // Draw "omedOS" to the right of the art, vertically centered, scaled 2x and white
    let suffix_x = art_start_x + art_w;
    let suffix_y = start_y + (art_h - text_h) / 2;
    let chars = ['o', 'm', 'e', 'd', 'O', 'S'];
    for (i, &ch) in chars.iter().enumerate() {
        fb::draw_char_scaled(ch, suffix_x + (i as i64) * 8 * text_scale, suffix_y, fb::Color::WHITE, None, text_scale);
    }
}

const MENU_ITEMS: [&str; 5] = [
    "1. Play Bad Apple",
    "2. Calculator",
    "3. System Info",
    "4. Open Desktop [glitchy]",
    "5. Shutdown",
];

fn menu_y_start() -> i64 {
    fb::height() as i64 / 2 + 40
}

fn draw_menu(selected: usize) {
    let sw = fb::width() as i64;
    let menu_y = menu_y_start();
    let line_height = 24;
    
    // Clear menu area only
    fb::fill_rect(0, menu_y - 10, sw, (MENU_ITEMS.len() as i64) * line_height + 30, fb::Color::BLACK);
    
    for (i, item) in MENU_ITEMS.iter().enumerate() {
        let iy = menu_y + (i as i64) * line_height;
        let color = if i == selected { fb::Color::YELLOW } else { fb::Color::LIGHT_GRAY };
        
        if i == selected {
            fb::fill_rect(sw / 2 - 140, iy - 2, 280, 18, fb::Color::new(40, 40, 80));
            fb::draw_text(">", sw / 2 - 150, iy + 1, fb::Color::YELLOW, None);
        }
        
        let tw = fb::text_width(item);
        fb::draw_text(item, (sw - tw) / 2, iy, color, None);
    }
    
    let hint = "Use arrow keys or press 1-5";
    let hw = fb::text_width(hint);
    fb::draw_text(hint, (sw - hw) / 2, menu_y + (MENU_ITEMS.len() as i64) * line_height + 10, fb::Color::GRAY, None);
}

/// Fast update: only redraw the menu lines, not the blackhole art
fn draw_menu_fast(selected: usize) {
    let sw = fb::width() as i64;
    let menu_y = menu_y_start();
    let line_height = 24;
    
    for (i, item) in MENU_ITEMS.iter().enumerate() {
        let iy = menu_y + (i as i64) * line_height;
        // Clear just this line
        fb::fill_rect(0, iy - 2, sw, 20, fb::Color::BLACK);
        let color = if i == selected { fb::Color::YELLOW } else { fb::Color::LIGHT_GRAY };
        
        if i == selected {
            fb::fill_rect(sw / 2 - 140, iy - 2, 280, 18, fb::Color::new(40, 40, 80));
            fb::draw_text(">", sw / 2 - 150, iy + 1, fb::Color::YELLOW, None);
        }
        
        let tw = fb::text_width(item);
        fb::draw_text(item, (sw - tw) / 2, iy, color, None);
    }
}

fn show_info_screen() {
    let sw = fb::width() as i64;
    let sh = fb::height() as i64;
    
    fb::clear_screen(fb::Color::BLACK);
    
    let lines = [
        "=== DoomedOS System Info ===",
        "",
        "OS:      DoomedOS v1.0",
        "Kernel:  Rust bare-metal x86_64",
        "Boot:    Limine bootloader",
        "Display: Framebuffer (BGRA)",
        "Input:   PS/2 Keyboard + Mouse",
        "",
        "Features:",
        "  - Window Manager",
        "  - Desktop Environment",
        "  - Bad Apple Video Player",
        "  - Text-based Menu System",
        "  - Calculator",
        "",
        "Built with love and Rust <3",
        "",
        "Press any key to return...",
    ];
    
    let start_y = (sh - (lines.len() as i64) * 20) / 2;
    for (i, line) in lines.iter().enumerate() {
        let ly = start_y + (i as i64) * 20;
        let color = if i == 0 { fb::Color::CYAN }
            else if line.starts_with("  -") { fb::Color::GREEN }
            else { fb::Color::WHITE };
        let tw = fb::text_width(line);
        fb::draw_text(line, (sw - tw) / 2, ly, color, None);
    }
}

fn run_calculator() {
    let sw = fb::width() as i64;
    let sh = fb::height() as i64;
    
    fb::clear_screen(fb::Color::BLACK);
    
    let title = "=== DoomedOS Calculator ===";
    let tw = fb::text_width(title);
    fb::draw_text(title, (sw - tw) / 2, 40, fb::Color::CYAN, None);
    
    let mut display: i64 = 0;
    let mut prev: i64 = 0;
    let mut op: u8 = b'+';
    let mut new_num = true;
    let mut running = true;
    
    let btn_labels = ["7", "8", "9", "/", "4", "5", "6", "*", "1", "2", "3", "-", "0", "C", "=", "+"];
    
    let btn_start_y: i64 = 140;
    let btn_w: i64 = 60;
    let btn_h: i64 = 36;
    let gap: i64 = 6;
    let grid_w = 4 * btn_w + 3 * gap;
    let btn_start_x = (sw - grid_w) / 2;
    
    let calc_draw = |display: i64, btn_labels: &[&str; 16]| {
        // Draw display
        fb::fill_rect(sw / 2 - 150, 80, 300, 40, fb::Color::new(20, 40, 20));
        fb::draw_rect(sw / 2 - 150, 80, 300, 40, fb::Color::GREEN);
        
        let mut num_buf = [0u8; 20];
        let mut len = 0;
        let mut v = display.unsigned_abs();
        if display < 0 { num_buf[0] = b'-'; len = 1; }
        let start = len;
        if v == 0 { num_buf[len] = b'0'; len += 1; }
        while v > 0 && len < 19 {
            for j in (start..len).rev() { num_buf[j + 1] = num_buf[j]; }
            num_buf[start] = b'0' + (v % 10) as u8;
            len += 1;
            v /= 10;
        }
        let display_str = unsafe { core::str::from_utf8_unchecked(&num_buf[..len]) };
        let dw = fb::text_width(display_str);
        fb::draw_text(display_str, sw / 2 + 140 - dw - 8, 92, fb::Color::GREEN, None);
        
        // Draw buttons
        for row in 0..4i64 {
            for col in 0..4i64 {
                let idx = (row * 4 + col) as usize;
                let bx = btn_start_x + col * (btn_w + gap);
                let by = btn_start_y + row * (btn_h + gap);
                let btn = btn_labels[idx];
                let color = if btn == "=" { fb::Color::new(40, 120, 40) }
                    else if btn == "C" { fb::Color::new(120, 40, 40) }
                    else { fb::Color::new(50, 50, 70) };
                fb::fill_rect(bx, by, btn_w, btn_h, color);
                fb::draw_rect(bx, by, btn_w, btn_h, fb::Color::GRAY);
                let ttw = fb::text_width(btn);
                fb::draw_text(btn, bx + (btn_w - ttw) / 2, by + 10, fb::Color::WHITE, None);
            }
        }
    };
    
    calc_draw(display, &btn_labels);
    
    let esc_hint = "Press ESC or click outside to return";
    let hw = fb::text_width(esc_hint);
    fb::draw_text(esc_hint, (sw - hw) / 2, btn_start_y + 4 * (btn_h + gap) + 20, fb::Color::GRAY, None);
    
    // Mouse cursor with save/restore to avoid ghost copies
    const CURSOR_SIZE: i64 = 9;
    let mut last_mx: i64 = -1;
    let mut last_my: i64 = -1;
    // Save buffer for pixels under cursor area (CURSOR_SIZE x CURSOR_SIZE)
    let mut saved_pixels = [[fb::Color::BLACK; CURSOR_SIZE as usize]; CURSOR_SIZE as usize];
    let mut has_saved = false;
    
    let erase_cursor = |has_saved: bool, saved: &[[fb::Color; CURSOR_SIZE as usize]; CURSOR_SIZE as usize], ox: i64, oy: i64| {
        if has_saved {
            for dy in 0..CURSOR_SIZE {
                for dx in 0..CURSOR_SIZE {
                    let px = ox + dx;
                    let py = oy + dy;
                    if px >= 0 && py >= 0 && px < sw && py < sh {
                        fb::put_pixel(px, py, saved[dy as usize][dx as usize]);
                    }
                }
            }
        }
    };
    
    let save_pixels = |saved: &mut [[fb::Color; CURSOR_SIZE as usize]; CURSOR_SIZE as usize], ox: i64, oy: i64| {
        for dy in 0..CURSOR_SIZE {
            for dx in 0..CURSOR_SIZE {
                let px = ox + dx;
                let py = oy + dy;
                if px >= 0 && py >= 0 && px < sw && py < sh {
                    saved[dy as usize][dx as usize] = fb::get_pixel(px, py);
                } else {
                    saved[dy as usize][dx as usize] = fb::Color::BLACK;
                }
            }
        }
    };
    
    let draw_cursor = |mx: i64, my: i64| {
        fb::put_pixel(mx, my, fb::Color::WHITE);
        for i in 1..8 {
            fb::put_pixel(mx + i, my + i, fb::Color::WHITE);
            fb::put_pixel(mx, my + i, fb::Color::WHITE);
            fb::put_pixel(mx + i, my, fb::Color::WHITE);
        }
    };
    
    // Draw initial cursor
    {
        let mx = input::mouse_x();
        let my = input::mouse_y();
        save_pixels(&mut saved_pixels, mx, my);
        has_saved = true;
        draw_cursor(mx, my);
        last_mx = mx;
        last_my = my;
    }
    
    while running {
        input::poll();
        
        let mx = input::mouse_x();
        let my = input::mouse_y();
        
        // Update cursor position
        if mx != last_mx || my != last_my {
            // Erase old cursor by restoring saved pixels
            erase_cursor(has_saved, &saved_pixels, last_mx, last_my);
            // Save pixels under new cursor position
            save_pixels(&mut saved_pixels, mx, my);
            has_saved = true;
            // Draw cursor at new position
            draw_cursor(mx, my);
            last_mx = mx;
            last_my = my;
        }
        
        // Handle mouse click on calculator buttons
        if input::mouse_left_clicked() {
            for row in 0..4i64 {
                for col in 0..4i64 {
                    let idx = (row * 4 + col) as usize;
                    let bx = btn_start_x + col * (btn_w + gap);
                    let by = btn_start_y + row * (btn_h + gap);
                    if mx >= bx && mx < bx + btn_w && my >= by && my < by + btn_h {
                        let btn = btn_labels[idx];
                        if btn == "C" {
                            display = 0;
                            prev = 0;
                            op = b'+';
                            new_num = true;
                        } else if btn == "=" {
                            display = match op {
                                b'+' => prev + display,
                                b'-' => prev - display,
                                b'*' => prev * display,
                                b'/' => if display != 0 { prev / display } else { 0 },
                                _ => display,
                            };
                            new_num = true;
                        } else if btn == "+" || btn == "-" || btn == "*" || btn == "/" {
                            prev = display;
                            op = btn.as_bytes()[0];
                            new_num = true;
                        } else {
                            // Digit
                            let digit = (btn.as_bytes()[0] - b'0') as i64;
                            if new_num {
                                display = digit;
                                new_num = false;
                            } else {
                                display = display * 10 + digit;
                            }
                        }
                        calc_draw(display, &btn_labels);
                        // Redraw ESC hint
                        let hw = fb::text_width(esc_hint);
                        fb::draw_text(esc_hint, (sw - hw) / 2, btn_start_y + 4 * (btn_h + gap) + 20, fb::Color::GRAY, None);
                        break;
                    }
                }
            }
        }
        
        if let Some(key) = input::get_key() {
            if key == input::KEY_ESC { running = false; break; }
            let ch = input::scancode_to_char(key);
            if let Some(c) = ch {
                match c {
                    '0'..='9' => {
                        let digit = (c as u8 - b'0') as i64;
                        if new_num {
                            display = digit;
                            new_num = false;
                        } else {
                            display = display * 10 + digit;
                        }
                        calc_draw(display, &btn_labels);
                    }
                    '+' | '-' | '*' | '/' => {
                        prev = display;
                        op = c as u8;
                        new_num = true;
                    }
                    '=' | '\n' => {
                        display = match op {
                            b'+' => prev + display,
                            b'-' => prev - display,
                            b'*' => prev * display,
                            b'/' => if display != 0 { prev / display } else { 0 },
                            _ => display,
                        };
                        new_num = true;
                        calc_draw(display, &btn_labels);
                    }
                    'c' | 'C' => {
                        display = 0;
                        prev = 0;
                        op = b'+';
                        new_num = true;
                        calc_draw(display, &btn_labels);
                    }
                    _ => {}
                }
            }
        }
        
        draw_cursor(mx, my);
        
        for _ in 0..5000 { core::hint::spin_loop(); }
    }
}

fn show_bad_apple() {
    // Play Bad Apple at native grid resolution, centered on screen
    let sw = fb::width() as i64;
    let sh = fb::height() as i64;
    
    // Native pixel size of the braille grid
    let grid_pixel_w = (crate::bad_apple::grid_w() as i64) * 8;   // 640
    let grid_pixel_h = (crate::bad_apple::grid_h() as i64) * 16;  // 480
    
    // Center the video with a small top bar for the hint
    let vid_x = (sw - grid_pixel_w) / 2;
    let vid_y = 18 + (sh - 18 - grid_pixel_h) / 2;
    let vid_w = grid_pixel_w;
    let vid_h = grid_pixel_h;
    
    // Clear screen once, draw hint
    fb::clear_screen(fb::Color::BLACK);
    let hint = "ESC to exit - Wait for it...";
    fb::draw_text(hint, 8, 2, fb::Color::GRAY, None);
    
    crate::bad_apple::start();
    
    // Draw initial frame
    crate::bad_apple::update_frame(vid_x, vid_y, vid_w, vid_h);
    
    loop {
        input::poll();
        
        if let Some(key) = input::get_key() {
            if key == input::KEY_ESC {
                crate::bad_apple::stop();
                break;
            }
        }
        
        // Update video frame
        if !crate::bad_apple::is_playing() {
            break;
        }
        crate::bad_apple::update_frame(vid_x, vid_y, vid_w, vid_h);
        
        for _ in 0..500 { core::hint::spin_loop(); }
    }
}

fn show_main_menu() {
    let mut selected: usize = 0;
    let menu_count = 5;
    let mut need_full_redraw = true;
    
    show_blackhole_art();
    draw_menu(selected);
    
    loop {
        input::poll();
        
        let mut menu_changed = false;
        let mut launched = false;
        
        if let Some(key) = input::get_key() {
            match key {
                0x80 => { // UP arrow
                    if selected > 0 { selected -= 1; menu_changed = true; }
                }
                0x81 => { // DOWN arrow
                    if selected < menu_count - 1 { selected += 1; menu_changed = true; }
                }
                input::KEY_ENTER => { // Enter key
                    launch_menu_item(selected);
                    launched = true;
                    need_full_redraw = true;
                }
                _ => {
                    let ch = input::scancode_to_char(key);
                    if let Some(c) = ch {
                        match c {
                            '1' => { selected = 0; launch_menu_item(selected); launched = true; need_full_redraw = true; }
                            '2' => { selected = 1; launch_menu_item(selected); launched = true; need_full_redraw = true; }
                            '3' => { selected = 2; launch_menu_item(selected); launched = true; need_full_redraw = true; }
                            '4' => { selected = 3; launch_menu_item(selected); launched = true; need_full_redraw = true; }
                            '5' => { selected = 4; launch_menu_item(selected); launched = true; need_full_redraw = true; }
                            _ => {}
                        }
                    }
                }
            }
        }
        
        if menu_changed {
            // Fast update: only redraw the menu lines
            draw_menu_fast(selected);
        } else if need_full_redraw {
            // Full redraw needed (after returning from a submenu)
            show_blackhole_art();
            draw_menu(selected);
            need_full_redraw = false;
        }
        
        for _ in 0..5000 { core::hint::spin_loop(); }
    }
}

fn launch_menu_item(idx: usize) {
    match idx {
        0 => show_bad_apple(),
        1 => run_calculator(),
        2 => {
            show_info_screen();
            // Wait for any key press
            loop {
                input::poll();
                if input::get_key().is_some() { break; }
                for _ in 0..5000 { core::hint::spin_loop(); }
            }
        }
        3 => {
            desktop::run(); // This never returns
        }
        4 => {
            fb::clear_screen(fb::Color::BLACK);
            let sw = fb::width() as i64;
            let sh = fb::height() as i64;
            let msg = "Shutting down DoomedOS...";
            let mw = fb::text_width(msg);
            fb::draw_text(msg, (sw - mw) / 2, sh / 2, fb::Color::RED, None);
            loop { core::hint::spin_loop(); }
        }
        _ => {}
    }
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    serial_init();
    serial_write("\nDoomedOS: _start reached!\n");

    let fb_ok = init_framebuffer();

    if fb_ok {
        serial_write("FB: Initializing input...\n");
        input::init();
        serial_write("FB: Showing main menu...\n");
        show_main_menu();
    } else {
        serial_write("FB: Framebuffer NOT available.\n");
        loop {}
    }

    loop {}
}
