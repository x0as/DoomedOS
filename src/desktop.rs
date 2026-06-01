use crate::fb::{self, Color};
use crate::input;

const TASKBAR_H: i64 = 36;
const WINDOW_TITLE_H: i64 = 24;
const BORDER_W: i64 = 2;

struct Window {
    x: i64,
    y: i64,
    w: i64,
    h: i64,
    title: &'static str,
    visible: bool,
    focused: bool,
}

const MAX_WINDOWS: usize = 8;
static mut WINDOWS: [Window; MAX_WINDOWS] = [
    Window { x: 100, y: 80, w: 500, h: 350, title: "Bad Apple Player", visible: false, focused: false },
    Window { x: 150, y: 100, w: 450, h: 300, title: "System Info", visible: false, focused: false },
    Window { x: 200, y: 60, w: 480, h: 360, title: "Terminal", visible: false, focused: false },
    Window { x: 180, y: 120, w: 400, h: 300, title: "About DoomedOS", visible: false, focused: false },
    Window { x: 120, y: 90, w: 500, h: 400, title: "File Browser", visible: false, focused: false },
    Window { x: 160, y: 70, w: 420, h: 320, title: "Calculator", visible: false, focused: false },
    Window { x: 140, y: 110, w: 460, h: 340, title: "Text Editor", visible: false, focused: false },
    Window { x: 170, y: 90, w: 380, h: 280, title: "Snake Game", visible: false, focused: false },
];

static mut DRAGGING: bool = false;
static mut DRAG_WIN: usize = 0;
static mut DRAG_OFF_X: i64 = 0;
static mut DRAG_OFF_Y: i64 = 0;
static mut PREV_MOUSE_LEFT: bool = false;
static mut START_MENU_OPEN: bool = false;
static mut TICK: u64 = 0;
static mut LAST_F1_TICK: u64 = 0;
static mut TERMINAL_LINES: [[u8; 60]; 20] = [[0u8; 60]; 20];
static mut TERMINAL_LINE_COUNT: usize = 0;
static mut TERMINAL_INPUT: [u8; 60] = [0u8; 60];
static mut TERMINAL_INPUT_LEN: usize = 0;
static mut CALC_DISPLAY: i64 = 0;
static mut CALC_OP: u8 = b'+';
static mut CALC_PREV: i64 = 0;
static mut CALC_NEW_NUM: bool = true;
static mut CURSOR_SAVE: [u32; 144] = [0u32; 144]; // save 12x12 pixels under cursor
static mut CURSOR_SAVE_X: i64 = 0;
static mut CURSOR_SAVE_Y: i64 = 0;

pub fn init() {
    unsafe {
        for w in WINDOWS.iter_mut() {
            w.visible = false;
            w.focused = false;
        }
    }
}

fn draw_window_border(idx: usize) {
    unsafe {
        let w = &WINDOWS[idx];
        if !w.visible { return; }
        let border_color = if w.focused { Color::new(80, 140, 220) } else { Color::GRAY };
        fb::fill_rect(w.x - BORDER_W, w.y - WINDOW_TITLE_H, w.w + BORDER_W * 2, WINDOW_TITLE_H + BORDER_W, border_color);
        fb::fill_rect(w.x - BORDER_W, w.y - WINDOW_TITLE_H, BORDER_W, w.h + WINDOW_TITLE_H + BORDER_W, border_color);
        fb::fill_rect(w.x + w.w, w.y - WINDOW_TITLE_H, BORDER_W, w.h + WINDOW_TITLE_H + BORDER_W, border_color);
        fb::fill_rect(w.x - BORDER_W, w.y + w.h, w.w + BORDER_W * 2, BORDER_W, border_color);
        let title_bg = if w.focused { Color::new(30, 60, 140) } else { Color::DARK_GRAY };
        fb::fill_rect(w.x, w.y - WINDOW_TITLE_H, w.w, WINDOW_TITLE_H, title_bg);
        fb::draw_text(w.title, w.x + 8, w.y - WINDOW_TITLE_H + 4, Color::WHITE, None);
        fb::fill_rect(w.x + w.w - 20, w.y - WINDOW_TITLE_H + 2, 16, 16, Color::RED);
        fb::draw_text("x", w.x + w.w - 18, w.y - WINDOW_TITLE_H + 4, Color::WHITE, None);
        fb::fill_rect(w.x, w.y, w.w, w.h, Color::new(30, 30, 40));
    }
}

fn draw_taskbar() {
    let sw = fb::width() as i64;
    let sh = fb::height() as i64;
    let tb_y = sh - TASKBAR_H;
    fb::fill_rect(0, tb_y, sw, TASKBAR_H, Color::new(40, 40, 50));
    fb::draw_hline(0, tb_y, sw, Color::new(70, 70, 90));
    let start_w = 80;
    let start_color = if unsafe { START_MENU_OPEN } { Color::new(60, 100, 180) } else { Color::new(40, 70, 140) };
    fb::fill_rect(2, tb_y + 3, start_w, TASKBAR_H - 6, start_color);
    fb::draw_text(" Start", 6, tb_y + 10, Color::WHITE, None);
    let mut btn_x = start_w + 8;
    unsafe {
        for i in 0..MAX_WINDOWS {
            if WINDOWS[i].visible {
                let btn_w = 120;
                let btn_color = if WINDOWS[i].focused { Color::new(60, 90, 160) } else { Color::new(50, 50, 65) };
                fb::fill_rect(btn_x, tb_y + 3, btn_w, TASKBAR_H - 6, btn_color);
                let title_str = WINDOWS[i].title;
                let display_len = if title_str.len() > 14 { 14 } else { title_str.len() };
                fb::draw_text(&title_str[..display_len], btn_x + 4, tb_y + 10, Color::WHITE, None);
                btn_x += btn_w + 2;
            }
        }
    }
}

fn draw_start_menu() {
    let sw = fb::width() as i64;
    let sh = fb::height() as i64;
    let menu_w = 200;
    let menu_h = 260;
    let menu_x = 2;
    let menu_y = sh - TASKBAR_H - menu_h;
    fb::fill_rect(menu_x, menu_y, menu_w, menu_h, Color::new(40, 50, 80));
    fb::draw_rect(menu_x, menu_y, menu_w, menu_h, Color::new(80, 120, 200));
    fb::draw_text(" DoomedOS v1.0", menu_x + 8, menu_y + 8, Color::CYAN, None);
    fb::draw_hline(menu_x + 5, menu_y + 28, menu_w - 10, Color::new(80, 120, 200));
    let items = [
        " Bad Apple Player",
        " System Info",
        " Terminal",
        " About DoomedOS",
        " File Browser",
        " Calculator",
        " Text Editor",
        " Snake Game",
        " Shutdown",
    ];
    for (i, item) in items.iter().enumerate() {
        let iy = menu_y + 36 + (i as i64) * 24;
        if iy + 24 > menu_y + menu_h { break; }
        let mx = input::mouse_x();
        let my = input::mouse_y();
        if mx >= menu_x + 4 && mx < menu_x + menu_w - 4 && my >= iy && my < iy + 24 {
            fb::fill_rect(menu_x + 4, iy, menu_w - 8, 24, Color::new(60, 90, 160));
        }
        fb::draw_text(item, menu_x + 8, iy + 4, Color::WHITE, None);
    }
}

fn focus_window(idx: usize) {
    unsafe {
        for i in 0..MAX_WINDOWS {
            WINDOWS[i].focused = false;
        }
        WINDOWS[idx].focused = true;
        if idx > 0 {
            WINDOWS.swap(idx, 0);
        }
    }
}

fn draw_doom_logo(x: i64, y: i64, scale: i64) {
    let skull = [
        "   XXXXX   XXXXX   ",
        "  XXXXXXX XXXXXXX  ",
        "  XXXXXXXXXXXXXXX  ",
        " XXXXXX  X  XXXXXX ",
        " XXXXX XXXXX XXXXX ",
        " XXXXX XXXXX XXXXX ",
        "  XXX XXXXXXX XXX  ",
        "   X  X XXX X  X   ",
        "      XXX XXX      ",
        "       XXXXX       ",
        "      XXXXXXX      ",
    ];
    for (row, line) in skull.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            if ch == 'X' {
                for sy in 0..scale {
                    for sx in 0..scale {
                        fb::put_pixel(x + (col as i64) * scale + sx, y + (row as i64) * scale + sy, Color::ORANGE);
                    }
                }
            }
        }
    }
}

fn draw_welcome_screen() {
    let sw = fb::width() as i64;
    let sh = fb::height() as i64;
    fb::clear_screen(Color::BLACK);
    for y in 0..sh {
        let brightness = 15 + ((y as f32 / sh as f32) * 25.0) as u8;
        fb::draw_hline(0, y, sw, Color::new(brightness, brightness / 3, brightness / 4));
    }

    // Vertically center all content as a group
    // Content: title(24 scaled) + gap(40) + subtitle(16) + gap(40) + loading(16) + gap(20) + bar(16) + gap(30) + prompt(16) ≈ 218
    let total_content_h = 220i64;
    let base_y = (sh - total_content_h) / 2;

    // Title "DOOMEDOS" centered, scaled
    let title = "DOOMEDOS";
    let title_w = fb::text_width(title) * 3;
    let tx = (sw - title_w) / 2;
    let title_y = base_y;
    fb::draw_char_scaled('D', tx, title_y, Color::new(220, 100, 20), None, 3);
    fb::draw_char_scaled('O', tx + 24, title_y, Color::new(220, 120, 20), None, 3);
    fb::draw_char_scaled('O', tx + 48, title_y, Color::new(220, 140, 20), None, 3);
    fb::draw_char_scaled('M', tx + 72, title_y, Color::new(220, 100, 20), None, 3);
    fb::draw_char_scaled('E', tx + 96, title_y, Color::new(220, 120, 20), None, 3);
    fb::draw_char_scaled('D', tx + 120, title_y, Color::new(220, 140, 20), None, 3);
    fb::draw_char_scaled('O', tx + 144, title_y, Color::new(220, 100, 20), None, 3);
    fb::draw_char_scaled('S', tx + 168, title_y, Color::new(220, 120, 20), None, 3);

    let sub = "Welcome to DoomedOS";
    let sub_w = fb::text_width(sub);
    fb::draw_text(sub, (sw - sub_w) / 2, title_y + 40, Color::LIGHT_GRAY, None);

    let loading = "Loading...";
    let lw = fb::text_width(loading);
    fb::draw_text(loading, (sw - lw) / 2, title_y + 80, Color::GRAY, None);

    let bar_x = (sw - 300) / 2;
    let bar_y = title_y + 100;
    fb::draw_rect(bar_x, bar_y, 300, 16, Color::new(100, 50, 20));
    for progress in 0..296 {
        fb::fill_rect(bar_x + 2 + progress, bar_y + 2, 1, 12, Color::new(200, 100 + (progress / 3) as u8, 20));
        for _ in 0..50000 {
            core::hint::spin_loop();
        }
    }

    let prompt = "Click anywhere or press any key to continue...";
    let pw = fb::text_width(prompt);
    fb::draw_text(prompt, (sw - pw) / 2, bar_y + 50, Color::DARK_GRAY, None);
}

fn wait_for_input() {
    loop {
        input::poll();
        if input::mouse_left() || input::get_key().is_some() {
            return;
        }
        for _ in 0..10000 { core::hint::spin_loop(); }
    }
}

fn draw_wallpaper() {
    let sw = fb::width() as i64;
    let sh = fb::height() as i64;
    fb::fill_rect(0, 0, sw, sh, Color::new(18, 25, 55));
    let doom_text = "DOOMEDOS";
    let dtw = fb::text_width(doom_text);
    fb::draw_text(doom_text, (sw - dtw) / 2, (sh - TASKBAR_H) / 2 - 20, Color::new(40, 60, 100), None);
    let ver = "v1.0 - Bare Metal Desktop Environment";
    let vw = fb::text_width(ver);
    fb::draw_text(ver, (sw - vw) / 2, (sh - TASKBAR_H) / 2 + 10, Color::new(30, 45, 70), None);
    draw_desktop_icons();
}

fn draw_desktop_icons() {
    let icons = [
        ("Bad Apple", 0),
        ("Sys Info", 1),
        ("Terminal", 2),
        ("About", 3),
        ("Files", 4),
        ("Calc", 5),
        ("Editor", 6),
        ("Snake", 7),
    ];
    let icon_size = 48;
    let icon_spacing = 80;
    let start_x = 30;
    let start_y = 30;
    for (i, (name, win_idx)) in icons.iter().enumerate() {
        let ix = start_x + ((i as i64) % 2) * icon_spacing;
        let iy = start_y + ((i as i64) / 2) * (icon_size + 32);
        let colors = [Color::CYAN, Color::GREEN, Color::YELLOW, Color::MAGENTA, Color::ORANGE, Color::new(100, 200, 255), Color::new(255, 180, 100), Color::new(180, 255, 100)];
        fb::fill_rect(ix + 8, iy, 32, 32, colors[i]);
        fb::draw_rect(ix + 8, iy, 32, 32, Color::WHITE);
        let nw = fb::text_width(name);
        fb::draw_text(name, ix + (icon_size - nw) / 2, iy + 36, Color::WHITE, None);
    }
}

fn handle_desktop_click(mx: i64, my: i64) {
    let sw = fb::width() as i64;
    let sh = fb::height() as i64;
    let tb_y = sh - TASKBAR_H;
    if mx >= 2 && mx < 82 && my >= tb_y + 3 && my < tb_y + TASKBAR_H - 3 {
        unsafe { START_MENU_OPEN = !START_MENU_OPEN; }
        return;
    }
    if unsafe { START_MENU_OPEN } {
        let menu_x = 2;
        let menu_y = sh - TASKBAR_H - 260;
        if mx >= menu_x && mx < menu_x + 200 && my >= menu_y && my < sh - TASKBAR_H {
            let item_titles = [
                "Bad Apple Player", "System Info", "Terminal",
                "About DoomedOS", "File Browser", "Calculator",
                "Text Editor", "Snake Game",
            ];
            let item_labels = [
                " Bad Apple Player", " System Info", " Terminal",
                " About DoomedOS", " File Browser", " Calculator",
                " Text Editor", " Snake Game", " Shutdown",
            ];
            for i in 0..item_labels.len() {
                let iy = menu_y + 36 + (i as i64) * 24;
                if my >= iy && my < iy + 24 {
                    unsafe {
                        START_MENU_OPEN = false;
                        if i < item_titles.len() {
                            for j in 0..MAX_WINDOWS {
                                if WINDOWS[j].title == item_titles[i] {
                                    WINDOWS[j].visible = true;
                                    focus_window(j);
                                    break;
                                }
                            }
                        } else {
                            fb::clear_screen(Color::BLACK);
                            fb::draw_text("Shutting down...", sw / 2 - 80, sh / 2, Color::RED, None);
                            loop { core::hint::spin_loop(); }
                        }
                    }
                    return;
                }
            }
        }
        unsafe { START_MENU_OPEN = false; }
        return;
    }
    let icon_titles = [
        "Bad Apple Player", "System Info", "Terminal", "About DoomedOS",
        "File Browser", "Calculator", "Text Editor", "Snake Game",
    ];
    let icon_size = 48;
    let icon_spacing = 80;
    for (i, &title) in icon_titles.iter().enumerate() {
        let ix = 30 + ((i as i64) % 2) * icon_spacing;
        let iy = 30 + ((i as i64) / 2) * (icon_size + 32);
        if mx >= ix && mx < ix + icon_size && my >= iy && my < iy + icon_size + 16 {
            unsafe {
                for j in 0..MAX_WINDOWS {
                    if WINDOWS[j].title == title {
                        WINDOWS[j].visible = true;
                        focus_window(j);
                        break;
                    }
                }
            }
            return;
        }
    }
    unsafe {
        for i in (0..MAX_WINDOWS).rev() {
            let w = &WINDOWS[i];
            if !w.visible { continue; }
            if mx >= w.x && mx < w.x + w.w && my >= w.y - WINDOW_TITLE_H && my < w.y {
                if mx >= w.x + w.w - 20 && mx < w.x + w.w - 4 {
                    WINDOWS[i].visible = false;
                    WINDOWS[i].focused = false;
                    return;
                }
                DRAGGING = true;
                DRAG_WIN = i;
                DRAG_OFF_X = mx - w.x;
                DRAG_OFF_Y = my - w.y;
                focus_window(i);
                return;
            }
            if mx >= w.x && mx < w.x + w.w && my >= w.y && my < w.y + w.h {
                focus_window(i);
                return;
            }
        }
    }
}

fn draw_window_content(idx: usize) {
    unsafe {
        let w = &WINDOWS[idx];
        if !w.visible { return; }
        let x = w.x;
        let y = w.y;
        let wi = w.w;
        let he = w.h;
        let title = w.title;
        match title {
            "Bad Apple Player" => draw_bad_apple_app(x, y, wi, he),
            "System Info" => draw_sysinfo_app(x, y, wi, he),
            "Terminal" => draw_terminal_app(x, y, wi, he),
            "About DoomedOS" => draw_about_app(x, y, wi, he),
            "File Browser" => draw_filebrowser_app(x, y, wi, he),
            "Calculator" => draw_calculator_app(x, y, wi, he),
            "Text Editor" => draw_texteditor_app(x, y, wi, he),
            "Snake Game" => draw_snake_app(x, y, wi, he),
            _ => {}
        }
    }
}

fn draw_bad_apple_app(x: i64, y: i64, w: i64, h: i64) {
    if crate::bad_apple::is_playing() {
        // Render video frame inside the window content area
        crate::bad_apple::update_frame(x, y, w, h);
        fb::draw_text("Wait for it...", x + 4, y + 4, Color::GRAY, None);
    } else {
        fb::draw_text("Bad Apple Player", x + 10, y + 10, Color::CYAN, None);
        fb::draw_text("[F1] Play Bad Apple", x + 10, y + 35, Color::YELLOW, None);
        fb::draw_text("Close window to stop", x + 10, y + 55, Color::GRAY, None);
        fb::draw_text("Uses braille characters", x + 10, y + 75, Color::GRAY, None);
        let tw = fb::text_width("Bad Apple Player - Ready");
        fb::draw_text("Status: Ready", x + (w - tw) / 2, y + h - 25, Color::GREEN, None);
    }
}

fn draw_sysinfo_app(x: i64, y: i64, w: i64, h: i64) {
    let lines = [
        "=== DoomedOS System Info ===",
        "",
        "OS:     DoomedOS v1.0",
        "Kernel: Rust bare-metal x86_64",
        "Boot:   Limine bootloader",
        "Display: Framebuffer (BGRA)",
        "Input:  PS/2 Keyboard + Mouse",
        "",
        "Features:",
        "  - Window Manager",
        "  - Desktop Environment",
        "  - Bad Apple Video Player",
        "  - Multiple Applications",
        "",
        "Built with love and Rust <3",
    ];
    for (i, line) in lines.iter().enumerate() {
        let ly = y + 10 + (i as i64) * 18;
        if ly + 18 > y + h { break; }
        let color = if i == 0 { Color::CYAN } else { Color::WHITE };
        fb::draw_text(line, x + 10, ly, color, None);
    }
}

fn draw_terminal_app(x: i64, y: i64, w: i64, h: i64) {
    fb::fill_rect(x, y, w, h, Color::new(10, 10, 20));
    unsafe {
        if TERMINAL_LINE_COUNT == 0 {
            TERMINAL_LINES[0] = [0u8; 60];
            let welcome = b"Welcome to DoomedOS Terminal!";
            for (i, &b) in welcome.iter().enumerate() { TERMINAL_LINES[0][i] = b; }
            TERMINAL_LINES[1] = [0u8; 60];
            let help = b"Type 'help' for commands.";
            for (i, &b) in help.iter().enumerate() { TERMINAL_LINES[1][i] = b; }
            TERMINAL_LINE_COUNT = 2;
        }
        for i in 0..TERMINAL_LINE_COUNT {
            let ly = y + 8 + (i as i64) * 16;
            if ly + 16 > y + h - 24 { break; }
            let mut s = [0u8; 61];
            let mut len = 0;
            for j in 0..60 {
                if TERMINAL_LINES[i][j] == 0 { break; }
                s[j] = TERMINAL_LINES[i][j];
                len += 1;
            }
            if len > 0 {
                let text = core::str::from_utf8_unchecked(&s[..len]);
                fb::draw_text(text, x + 8, ly, Color::GREEN, None);
            }
        }
        let prompt_y = y + h - 24;
        fb::draw_hline(x + 4, prompt_y - 4, w - 8, Color::new(40, 40, 60));
        let mut prompt = [0u8; 70];
        prompt[0] = b'>';
        prompt[1] = b' ';
        for i in 0..TERMINAL_INPUT_LEN {
            prompt[i + 2] = TERMINAL_INPUT[i];
        }
        let blink = (TICK / 20) % 2 == 0;
        if blink { prompt[TERMINAL_INPUT_LEN + 2] = b'_'; }
        let plen = TERMINAL_INPUT_LEN + 2 + if blink { 1 } else { 0 };
        let ptext = core::str::from_utf8_unchecked(&prompt[..plen]);
        fb::draw_text(ptext, x + 8, prompt_y, Color::WHITE, None);
    }
}

fn handle_terminal_key(key: u8) {
    unsafe {
        if key == input::KEY_ENTER {
            let mut cmd = [0u8; 61];
            for i in 0..TERMINAL_INPUT_LEN {
                cmd[i] = TERMINAL_INPUT[i];
            }
            cmd[TERMINAL_INPUT_LEN] = 0;
            let cmd_str = core::str::from_utf8_unchecked(&cmd[..TERMINAL_INPUT_LEN]);
            if TERMINAL_LINE_COUNT < 18 {
                let line = &mut TERMINAL_LINES[TERMINAL_LINE_COUNT];
                *line = [0u8; 60];
                for (i, &b) in cmd.iter().take(59).enumerate() {
                    line[i + 1] = b;
                }
                line[0] = b'>';
                TERMINAL_LINE_COUNT += 1;
            }
            let response = if cmd_str == "help" {
                "Commands: help, clear, info, echo, about"
            } else if cmd_str == "clear" {
                TERMINAL_LINE_COUNT = 0;
                TERMINAL_INPUT_LEN = 0;
                return;
            } else if cmd_str == "info" {
                "DoomedOS v1.0 - Rust Kernel"
            } else if cmd_str == "about" {
                "DoomedOS by the doom team"
            } else if cmd_str.starts_with("echo ") {
                &cmd_str[5..]
            } else if cmd_str.len() > 0 {
                "Unknown command. Type 'help'."
            } else {
                ""
            };
            if response.len() > 0 && TERMINAL_LINE_COUNT < 19 {
                let line = &mut TERMINAL_LINES[TERMINAL_LINE_COUNT];
                *line = [0u8; 60];
                for (i, b) in response.bytes().take(59).enumerate() {
                    line[i] = b;
                }
                TERMINAL_LINE_COUNT += 1;
            }
            TERMINAL_INPUT_LEN = 0;
        } else if key == input::KEY_BACKSPACE {
            if TERMINAL_INPUT_LEN > 0 { TERMINAL_INPUT_LEN -= 1; }
        } else {
            let ch = input::scancode_to_char(key);
            if let Some(c) = ch {
                if TERMINAL_INPUT_LEN < 58 {
                    TERMINAL_INPUT[TERMINAL_INPUT_LEN] = c as u8;
                    TERMINAL_INPUT_LEN += 1;
                }
            }
        }
    }
}

fn draw_about_app(x: i64, y: i64, w: i64, h: i64) {
    fb::draw_text("About DoomedOS", x + 10, y + 10, Color::CYAN, None);
    fb::draw_hline(x + 10, y + 30, w - 20, Color::GRAY);
    let lines = [
        "DoomedOS v1.0",
        "",
        "A bare-metal operating system",
        "written entirely in Rust.",
        "",
        "Features:",
        "  - Custom kernel from scratch",
        "  - Limine bootloader",
        "  - VGA/Framebuffer output",
        "  - PS/2 input drivers",
        "  - Window manager",
        "  - Desktop environment",
        "  - Bad Apple video player",
        "",
        "Powered by Rust and doom.",
    ];
    for (i, line) in lines.iter().enumerate() {
        let ly = y + 40 + (i as i64) * 18;
        if ly + 18 > y + h { break; }
        let color = if i == 0 { Color::YELLOW } else { Color::WHITE };
        fb::draw_text(line, x + 10, ly, color, None);
    }
}

fn draw_filebrowser_app(x: i64, y: i64, w: i64, h: i64) {
    fb::draw_text("File Browser", x + 10, y + 10, Color::CYAN, None);
    fb::draw_hline(x + 10, y + 28, w - 20, Color::GRAY);
    fb::draw_text("Path: /", x + 10, y + 36, Color::LIGHT_GRAY, None);
    let files = [
        ("[DIR]  boot/", Color::YELLOW),
        ("[DIR]  etc/", Color::YELLOW),
        ("[DIR]  home/", Color::YELLOW),
        ("[DIR]  usr/", Color::YELLOW),
        ("[FILE] kernel.bin", Color::WHITE),
        ("[FILE] limine.conf", Color::WHITE),
        ("[FILE] README.md", Color::WHITE),
        ("[FILE] doomos.iso", Color::GREEN),
        ("[FILE] Cargo.toml", Color::WHITE),
        ("[FILE] linker.ld", Color::WHITE),
    ];
    for (i, (name, color)) in files.iter().enumerate() {
        let ly = y + 58 + (i as i64) * 20;
        if ly + 20 > y + h { break; }
        fb::fill_rect(x + 10, ly - 2, w - 20, 18, Color::new(25, 25, 35));
        fb::draw_text(name, x + 14, ly, *color, None);
    }
}

fn draw_calculator_app(x: i64, y: i64, w: i64, h: i64) {
    fb::fill_rect(x + 10, y + 10, w - 20, 36, Color::new(20, 40, 20));
    fb::draw_rect(x + 10, y + 10, w - 20, 36, Color::GREEN);
    let mut num_buf = [0u8; 20];
    let display_str;
    unsafe {
        let mut v = CALC_DISPLAY.unsigned_abs();
        let mut len = 0;
        if CALC_DISPLAY < 0 { num_buf[0] = b'-'; len = 1; }
        let start = len;
        if v == 0 { num_buf[len] = b'0'; len += 1; }
        while v > 0 && len < 19 {
            for j in (start..len).rev() { num_buf[j + 1] = num_buf[j]; }
            num_buf[start] = b'0' + (v % 10) as u8;
            len += 1;
            v /= 10;
        }
        display_str = core::str::from_utf8_unchecked(&num_buf[..len]);
    }
    let dw = fb::text_width(display_str);
    fb::draw_text(display_str, x + w - 20 - dw, y + 20, Color::GREEN, None);
    let buttons = [
        ["7", "8", "9", "/"],
        ["4", "5", "6", "*"],
        ["1", "2", "3", "-"],
        ["0", "C", "=", "+"],
    ];
    let btn_w = (w - 60) / 4;
    let btn_h = 32;
    for (row, row_btns) in buttons.iter().enumerate() {
        for (col, &btn) in row_btns.iter().enumerate() {
            let bx = x + 15 + (col as i64) * (btn_w + 4);
            let by = y + 55 + (row as i64) * (btn_h + 4);
            let color = if btn == "=" { Color::new(40, 120, 40) } else if btn == "C" { Color::new(120, 40, 40) } else { Color::new(50, 50, 70) };
            fb::fill_rect(bx, by, btn_w, btn_h, color);
            fb::draw_rect(bx, by, btn_w, btn_h, Color::GRAY);
            let tw = fb::text_width(btn);
            fb::draw_text(btn, bx + (btn_w - tw) / 2, by + 8, Color::WHITE, None);
        }
    }
}

fn handle_calculator_click(mx: i64, my: i64) {
    unsafe {
        for w in WINDOWS.iter() {
            if w.title == "Calculator" && w.visible {
                let x = w.x;
                let y = w.y;
                let wi = w.w;
                let btn_w = (wi - 60) / 4;
                let btn_h = 32;
                let buttons = [
                    ["7", "8", "9", "/"],
                    ["4", "5", "6", "*"],
                    ["1", "2", "3", "-"],
                    ["0", "C", "=", "+"],
                ];
                for (row, row_btns) in buttons.iter().enumerate() {
                    for (col, &btn) in row_btns.iter().enumerate() {
                        let bx = x + 15 + (col as i64) * (btn_w + 4);
                        let by = y + 55 + (row as i64) * (btn_h + 4);
                        if mx >= bx && mx < bx + btn_w && my >= by && my < by + btn_h {
                            if btn == "C" {
                                CALC_DISPLAY = 0;
                                CALC_PREV = 0;
                                CALC_OP = b'+';
                                CALC_NEW_NUM = true;
                            } else if btn == "=" {
                                CALC_DISPLAY = match CALC_OP {
                                    b'+' => CALC_PREV + CALC_DISPLAY,
                                    b'-' => CALC_PREV - CALC_DISPLAY,
                                    b'*' => CALC_PREV * CALC_DISPLAY,
                                    b'/' => if CALC_DISPLAY != 0 { CALC_PREV / CALC_DISPLAY } else { 0 },
                                    _ => CALC_DISPLAY,
                                };
                                CALC_NEW_NUM = true;
                            } else if btn == "+" || btn == "-" || btn == "*" || btn == "/" {
                                CALC_PREV = CALC_DISPLAY;
                                CALC_OP = btn.as_bytes()[0];
                                CALC_NEW_NUM = true;
                            } else {
                                let digit = btn.as_bytes()[0] - b'0';
                                if CALC_NEW_NUM {
                                    CALC_DISPLAY = digit as i64;
                                    CALC_NEW_NUM = false;
                                } else {
                                    CALC_DISPLAY = CALC_DISPLAY * 10 + digit as i64;
                                }
                            }
                            return;
                        }
                    }
                }
                return;
            }
        }
    }
}

fn draw_texteditor_app(x: i64, y: i64, w: i64, h: i64) {
    fb::draw_text("Text Editor", x + 10, y + 10, Color::CYAN, None);
    fb::draw_hline(x + 10, y + 28, w - 20, Color::GRAY);
    fb::fill_rect(x + 10, y + 34, w - 20, h - 44, Color::new(15, 15, 25));
    let sample = [
        "# DoomedOS Config",
        "",
        "[boot]",
        "timeout = 5",
        "default = doomos",
        "",
        "[kernel]",
        "path = /boot/kernel.bin",
        "protocol = limine",
        "",
        "[display]",
        "resolution = auto",
        "bpp = 32",
    ];
    for (i, line) in sample.iter().enumerate() {
        let ly = y + 38 + (i as i64) * 16;
        if ly + 16 > y + h - 10 { break; }
        let color = if line.starts_with('#') { Color::GREEN } else if line.starts_with('[') { Color::CYAN } else { Color::WHITE };
        fb::draw_text(line, x + 14, ly, color, None);
    }
}

fn draw_snake_app(x: i64, y: i64, w: i64, h: i64) {
    fb::draw_text("Snake Game - Coming Soon!", x + 10, y + 10, Color::YELLOW, None);
    fb::draw_text("Use arrow keys to play", x + 10, y + 35, Color::GRAY, None);
    fb::draw_text("Press F3 to start", x + 10, y + 55, Color::GRAY, None);
    let grid_x = x + 20;
    let grid_y = y + 80;
    let grid_w = (w - 40) / 10 * 10;
    let grid_h = (h - 100) / 10 * 10;
    fb::draw_rect(grid_x, grid_y, grid_w, grid_h, Color::GRAY);
    for gy in (0..grid_h).step_by(10) {
        for gx in (0..grid_w).step_by(10) {
            if (gx + gy) % 20 == 0 {
                fb::fill_rect(grid_x + gx, grid_y + gy, 10, 10, Color::new(20, 30, 20));
            }
        }
    }
    fb::draw_text("SNAKE", grid_x + grid_w / 2 - 20, grid_y + grid_h / 2 - 8, Color::GREEN, None);
}

pub fn run() {
    draw_welcome_screen();
    wait_for_input();
    draw_wallpaper();
    draw_taskbar();
    let mut last_mx: i64 = -1;
    let mut last_my: i64 = -1;
    let mut needs_redraw = true;
    let mut cursor_only = false;
    loop {
        input::poll();
        let mx = input::mouse_x();
        let my = input::mouse_y();
        let clicked = input::mouse_left_clicked();
        let mut had_input = false;
        let mut mouse_moved = false;
        if mx != last_mx || my != last_my {
            had_input = true;
            mouse_moved = true;
        }
        if clicked {
            had_input = true;
            mouse_moved = false;
            handle_desktop_click(mx, my);
            unsafe {
                for i in 0..MAX_WINDOWS {
                    if WINDOWS[i].title == "Calculator" && WINDOWS[i].visible && WINDOWS[i].focused {
                        if mx >= WINDOWS[i].x && mx < WINDOWS[i].x + WINDOWS[i].w
                            && my >= WINDOWS[i].y && my < WINDOWS[i].y + WINDOWS[i].h {
                            handle_calculator_click(mx, my);
                        }
                    }
                }
            }
        }
        if let Some(key) = input::get_key() {
            had_input = true;
            unsafe {
                if key == input::KEY_F1 && TICK - LAST_F1_TICK > 20 {
                    LAST_F1_TICK = TICK;
                    crate::bad_apple::toggle();
                    needs_redraw = true;
                }
            }
            unsafe {
                for i in 0..MAX_WINDOWS {
                    if WINDOWS[i].title == "Terminal" && WINDOWS[i].visible && WINDOWS[i].focused {
                        handle_terminal_key(key);
                        break;
                    }
                }
                if key == input::KEY_ESC {
                    START_MENU_OPEN = false;
                }
            }
        }
        unsafe {
            if DRAGGING {
                had_input = true;
                if input::mouse_left() {
                    let new_x = mx - DRAG_OFF_X;
                    let new_y = my - DRAG_OFF_Y;
                    if new_x != WINDOWS[DRAG_WIN].x || new_y != WINDOWS[DRAG_WIN].y {
                        needs_redraw = true;
                    }
                    WINDOWS[DRAG_WIN].x = new_x;
                    WINDOWS[DRAG_WIN].y = new_y;
                } else {
                    DRAGGING = false;
                    needs_redraw = true;
                }
            }
            TICK += 1;
        }
        // Keep redrawing if Bad Apple is playing (needs frame updates)
        let bad_apple_playing = crate::bad_apple::is_playing();
        if bad_apple_playing { had_input = true; }
        if !had_input && !needs_redraw {
            for _ in 0..10000 { core::hint::spin_loop(); }
            continue;
        }
        // If only mouse moved and no other state changed, just update cursor
        // BUT NOT when Bad Apple is playing — it needs frame updates every iteration
        if mouse_moved && !needs_redraw && !clicked && !bad_apple_playing {
            erase_mouse_cursor(last_mx, last_my);
            save_cursor_bg(mx, my);
            draw_mouse_cursor(mx, my);
            last_mx = mx;
            last_my = my;
            continue;
        }
        last_mx = mx;
        last_my = my;
        
        if bad_apple_playing {
            // FAST PATH: only update the video frame content area + cursor, not the whole desktop
            erase_mouse_cursor(last_mx, last_my);
            unsafe {
                for i in 0..MAX_WINDOWS {
                    if WINDOWS[i].visible && WINDOWS[i].title == "Bad Apple Player" {
                        let w = &WINDOWS[i];
                        crate::bad_apple::update_frame(w.x, w.y, w.w, w.h);
                        break;
                    }
                }
            }
            save_cursor_bg(mx, my);
            draw_mouse_cursor(mx, my);
            continue;
        }
        
        // Full redraw for structural changes (drag, window open/close, etc.)
        if needs_redraw {
            erase_mouse_cursor(last_mx, last_my);
            draw_wallpaper();
            unsafe {
                for i in 0..MAX_WINDOWS {
                    if WINDOWS[i].visible {
                        draw_window_border(i);
                        draw_window_content(i);
                    }
                }
            }
            draw_taskbar();
            unsafe {
                if START_MENU_OPEN { draw_start_menu(); }
            }
            save_cursor_bg(mx, my);
            draw_mouse_cursor(mx, my);
            needs_redraw = false;
            continue;
        }
        
        // Click-only update: redraw focused window borders and taskbar
        if clicked {
            erase_mouse_cursor(last_mx, last_my);
            unsafe {
                for i in 0..MAX_WINDOWS {
                    if WINDOWS[i].visible && WINDOWS[i].focused {
                        draw_window_border(i);
                        break;
                    }
                }
            }
            draw_taskbar();
            unsafe {
                if START_MENU_OPEN { draw_start_menu(); }
            }
            save_cursor_bg(mx, my);
            draw_mouse_cursor(mx, my);
            continue;
        }
        
        // Mouse-only movement: just update cursor
        erase_mouse_cursor(last_mx, last_my);
        save_cursor_bg(mx, my);
        draw_mouse_cursor(mx, my);
    }
}

fn erase_mouse_cursor(mx: i64, my: i64) {
    // Restore saved pixels under the old cursor position
    unsafe {
        for dy in 0..12i64 {
            for dx in 0..12i64 {
                let px = CURSOR_SAVE_X + dx;
                let py = CURSOR_SAVE_Y + dy;
                let idx = (dy * 12 + dx) as usize;
                fb::put_pixel_raw(px, py, CURSOR_SAVE[idx]);
            }
        }
    }
}

fn save_cursor_bg(mx: i64, my: i64) {
    // Save pixels under cursor before drawing
    unsafe {
        CURSOR_SAVE_X = mx;
        CURSOR_SAVE_Y = my;
        for dy in 0..12i64 {
            for dx in 0..12i64 {
                let idx = (dy * 12 + dx) as usize;
                CURSOR_SAVE[idx] = fb::get_pixel_raw(mx + dx, my + dy);
            }
        }
    }
}

fn draw_mouse_cursor(mx: i64, my: i64) {
    fb::put_pixel(mx, my, Color::WHITE);
    for i in 1..12 {
        fb::put_pixel(mx + i, my + i, Color::WHITE);
    }
    for i in 1..8 {
        fb::put_pixel(mx + i, my, Color::WHITE);
        fb::put_pixel(mx, my + i, Color::WHITE);
    }
    for i in 1..8 {
        fb::put_pixel(mx + i, my + i * 2, Color::WHITE);
    }
    fb::put_pixel(mx + 1, my + 1, Color::WHITE);
    fb::put_pixel(mx + 2, my + 1, Color::WHITE);
    fb::put_pixel(mx + 1, my + 2, Color::WHITE);
}