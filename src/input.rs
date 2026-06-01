use crate::{inb, outb};

static mut KEY_BUFFER: [u8; 256] = [0u8; 256];
static mut KEY_READ: usize = 0;
static mut KEY_WRITE: usize = 0;
static mut MOUSE_X: i64 = 400;
static mut MOUSE_Y: i64 = 300;
static mut MOUSE_PACKET: [u8; 3] = [0u8; 3];
static mut MOUSE_BYTE: usize = 0;
static mut MOUSE_LEFT: bool = false;
static mut MOUSE_RIGHT: bool = false;
static mut MOUSE_MIDDLE: bool = false;
static mut MOUSE_WHEEL: i8 = 0;
static mut LAST_KEY: u8 = 0;
static mut SHIFT_HELD: bool = false;

const SCANCODE_TO_ASCII: [u8; 128] = [
    0, 0, b'1', b'2', b'3', b'4', b'5', b'6',
    b'7', b'8', b'9', b'0', b'-', b'=', 0, 0,
    b'q', b'w', b'e', b'r', b't', b'y', b'u', b'i',
    b'o', b'p', b'[', b']', 0, 0, b'a', b's',
    b'd', b'f', b'g', b'h', b'j', b'k', b'l', b';',
    b'\'', b'`', 0, b'\\', b'z', b'x', b'c', b'v',
    b'b', b'n', b'm', b',', b'.', b'/', 0, b'*',
    0, b' ', 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, b'-', 0, 0, 0, b'+', 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
];

const SCANCODE_SHIFT: [u8; 128] = [
    0, 0, b'!', b'@', b'#', b'$', b'%', b'^',
    b'&', b'*', b'(', b')', b'_', b'+', 0, 0,
    b'Q', b'W', b'E', b'R', b'T', b'Y', b'U', b'I',
    b'O', b'P', b'{', b'}', 0, 0, b'A', b'S',
    b'D', b'F', b'G', b'H', b'J', b'K', b'L', b':',
    b'"', b'~', 0, b'|', b'Z', b'X', b'C', b'V',
    b'B', b'N', b'M', b'<', b'>', b'?', 0, b'*',
    0, b' ', 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, b'-', 0, 0, 0, b'+', 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
];

pub const KEY_BACKSPACE: u8 = 0x0E;
pub const KEY_TAB: u8 = 0x0F;
pub const KEY_ENTER: u8 = 0x1C;
pub const KEY_LCTRL: u8 = 0x1D;
pub const KEY_LSHIFT: u8 = 0x2A;
pub const KEY_RSHIFT: u8 = 0x36;
pub const KEY_LALT: u8 = 0x38;
pub const KEY_CAPS: u8 = 0x3A;
pub const KEY_F1: u8 = 0x3B;
pub const KEY_F2: u8 = 0x3C;
pub const KEY_F3: u8 = 0x3D;
pub const KEY_F4: u8 = 0x3E;
pub const KEY_F5: u8 = 0x3F;
pub const KEY_ESC: u8 = 0x01;
pub const KEY_UP: u8 = 0x80;
pub const KEY_DOWN: u8 = 0x81;
pub const KEY_LEFT: u8 = 0x82;
pub const KEY_RIGHT: u8 = 0x83;

fn ps2_wait_input() {
    let mut timeout = 100000;
    while timeout > 0 {
        if (inb(0x64) & 0x01) != 0 { return; }
        timeout -= 1;
    }
}

fn ps2_wait_output() {
    let mut timeout = 100000;
    while timeout > 0 {
        if (inb(0x64) & 0x02) == 0 { return; }
        timeout -= 1;
    }
}

fn ps2_mouse_write(val: u8) {
    ps2_wait_output();
    outb(0x64, 0xD4);
    ps2_wait_output();
    outb(0x60, val);
    ps2_wait_input();
    let _ = inb(0x60);
}

fn push_key(scancode: u8) {
    unsafe {
        let next = (KEY_WRITE + 1) % 256;
        if next != KEY_READ {
            KEY_BUFFER[KEY_WRITE] = scancode;
            KEY_WRITE = next;
        }
    }
}

fn process_keyboard(scancode: u8) {
    let released = scancode & 0x80 != 0;
    let code = scancode & 0x7F;

    if code == KEY_LSHIFT || code == KEY_RSHIFT {
        unsafe { SHIFT_HELD = !released; }
        return;
    }

    if !released {
        // Translate arrow key scancodes to custom key codes
        match code {
            0x48 => push_key(KEY_UP),    // Up arrow
            0x50 => push_key(KEY_DOWN),  // Down arrow
            0x4B => push_key(KEY_LEFT),  // Left arrow
            0x4D => push_key(KEY_RIGHT), // Right arrow
            _ => push_key(code),
        }
    }
}

fn process_mouse(byte: u8) {
    unsafe {
        if MOUSE_BYTE == 0 {
            if byte & 0x08 == 0 { return; }
            MOUSE_PACKET[0] = byte;
            MOUSE_BYTE = 1;
        } else if MOUSE_BYTE == 1 {
            MOUSE_PACKET[1] = byte;
            MOUSE_BYTE = 2;
        } else {
            MOUSE_PACKET[2] = byte;
            MOUSE_BYTE = 0;

            let status = MOUSE_PACKET[0];
            let mut dx = MOUSE_PACKET[1] as i8 as i64;
            let mut dy = MOUSE_PACKET[2] as i8 as i64;

            if status & 0x10 != 0 { dx |= !0xFF; }
            if status & 0x20 != 0 { dy |= !0xFF; }

            MOUSE_X += dx;
            MOUSE_Y -= dy;

            let w = crate::fb::width() as i64;
            let h = crate::fb::height() as i64;
            if MOUSE_X < 0 { MOUSE_X = 0; }
            if MOUSE_Y < 0 { MOUSE_Y = 0; }
            if MOUSE_X >= w { MOUSE_X = w - 1; }
            if MOUSE_Y >= h { MOUSE_Y = h - 1; }

            MOUSE_LEFT = status & 0x01 != 0;
            MOUSE_RIGHT = status & 0x02 != 0;
            MOUSE_MIDDLE = status & 0x04 != 0;
        }
    }
}

pub fn poll() {
    loop {
        let status = inb(0x64);
        if status & 0x01 == 0 { break; }

        if status & 0x20 != 0 {
            let byte = inb(0x60);
            process_mouse(byte);
        } else {
            let scancode = inb(0x60);
            process_keyboard(scancode);
        }
    }
}

pub fn init() {
    ps2_wait_output();
    outb(0x64, 0xAD);
    ps2_wait_output();
    outb(0x64, 0xA7);

    while (inb(0x64) & 0x01) != 0 {
        let _ = inb(0x60);
    }

    ps2_wait_output();
    outb(0x64, 0x20);
    ps2_wait_input();
    let mut config = inb(0x60);
    config |= 0x01;
    config |= 0x02;
    config &= !0x20;
    config &= !0x10;
    ps2_wait_output();
    outb(0x64, 0x60);
    ps2_wait_output();
    outb(0x60, config);

    ps2_wait_output();
    outb(0x64, 0xAE);

    ps2_mouse_write(0xFF);
    ps2_mouse_write(0xF6);
    ps2_mouse_write(0xF4);
}

pub fn get_key() -> Option<u8> {
    unsafe {
        if KEY_READ == KEY_WRITE { return None; }
        let code = KEY_BUFFER[KEY_READ];
        KEY_READ = (KEY_READ + 1) % 256;
        Some(code)
    }
}

pub fn scancode_to_char(scancode: u8) -> Option<char> {
    let code = scancode as usize;
    if code >= 128 { return None; }
    let ch = unsafe {
        if SHIFT_HELD { SCANCODE_SHIFT[code] } else { SCANCODE_TO_ASCII[code] }
    };
    if ch == 0 { None } else { Some(ch as char) }
}

pub fn mouse_x() -> i64 { unsafe { MOUSE_X } }
pub fn mouse_y() -> i64 { unsafe { MOUSE_Y } }
pub fn mouse_left() -> bool { unsafe { MOUSE_LEFT } }
pub fn mouse_right() -> bool { unsafe { MOUSE_RIGHT } }
pub fn mouse_left_clicked() -> bool {
    static mut PREV: bool = false;
    let cur = mouse_left();
    let clicked = cur && !unsafe { PREV };
    unsafe { PREV = cur; }
    clicked
}