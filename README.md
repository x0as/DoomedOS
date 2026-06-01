# DoomedOS

An educational operating system written from scratch in Rust, built to understand how computers actually work at the lowest level.

## About

DoomedOS is a bare-metal x86_64 operating system designed as a hands-on learning project. Rather than reading about how operating systems work, DoomedOS is built by implementing every piece from the ground up -- bootloader interaction, memory management, hardware communication, display rendering, and eventually much more.

The goal is to demystify what happens between pressing the power button and seeing pixels on screen. Every component is written to be readable and understandable, not to be clever or optimized. DoomedOS is the kind of project where you learn by building the thing you're trying to study.

## Current State

DoomedOS boots via the Limine bootloader and has grown into a fully interactive OS with a graphical interface, mouse support, and multiple built-in applications.

### Boot & Display
- Higher-half x86_64 kernel booting via Limine (BIOS mode)
- Direct framebuffer rendering with a built-in bitmap font (8x16 glyphs)
- Scaled text rendering (2x) for UI headers
- Braille-character rendering for ASCII art and Bad Apple video
- Debug output over serial port COM1

### Input
- Full PS/2 keyboard input with scancode-to-character translation
- PS/2 mouse input with smooth cursor movement, click detection, and cursor save/restore

### Main Menu
- Blackhole ASCII art title with large white "D" and "omedOS" text flanking it
- 5-option menu: Play Bad Apple, Calculator, System Info, Open Desktop, Shutdown
- Yellow pointer cursor navigable with arrow keys or number keys (1-5)
- Fast menu redraw (only updates changed lines, preserving the blackhole art)

### Bad Apple Player
- Full Bad Apple video rendered in braille characters at 640x480 native resolution
- Centered on screen with "ESC to exit - Wait for it..." hint text
- Plays on the main menu screen as a selectable option

### Calculator
- Functional calculator with +, -, *, /, =, and C operations
- Mouse click support on calculator buttons
- Keyboard input support (digits and operators)
- Visual mouse cursor with pixel save/restore

### System Info Screen
- Displays OS name, kernel type, bootloader, display mode, input methods, and feature list
- Press any key to return to main menu

### Desktop Environment
- Full window manager with drag, resize, minimize, close, and focus-to-front
- Right-click context menu (New Window, Tile Windows, Cascade Windows, About, Refresh)
- Desktop icons for Text Editor, Calculator, Bad Apple, and System Info
- Text Editor with typing support, word wrap, and cursor
- Calculator app with mouse-clickable buttons
- Bad Apple video player integrated into the desktop
- System info panel
- Welcome screen with centered feature description and "Press ENTER to open Desktop" prompt
- Taskbar with start button and open window tabs
- Boot splash screen with "DoomedOS" title

## Roadmap

- [x] Boot via Limine bootloader
- [x] Framebuffer-based text rendering
- [x] Serial debug output (COM1)
- [x] PS/2 keyboard input
- [x] PS/2 mouse input
- [x] Interactive main menu with arrow key navigation
- [x] Bad Apple video player (braille-based)
- [x] Calculator (keyboard + mouse)
- [x] System info screen
- [x] Desktop environment with window manager
- [x] Context menus and desktop icons
- [x] Text editor
- [ ] Physical and virtual memory management (paging, frame allocator)
- [ ] Interrupt handling (IDT, IRQs)
- [ ] A simple shell / terminal emulator
- [ ] Filesystem support
- [ ] User-space programs
- [ ] Process scheduling
- [ ] Networking

## Requirements

- Rust nightly toolchain (`rustup toolchain install nightly`)
- `rust-src` component (`rustup component add rust-src --toolchain nightly`)
- `llvm-tools-preview` component (`rustup component add llvm-tools-preview --toolchain nightly`)
- Limine bootloader binaries (placed in `limine-binary/limine-binary/`)
- xorriso (for ISO creation)
- QEMU (for testing)

## Building and Running

```
run.bat
```

This will compile the kernel, create a bootable ISO with Limine, and launch QEMU.

## Project Structure

```
src/
  main.rs            - Kernel entry, main menu, calculator, Bad Apple launcher, system info
  fb.rs              - Framebuffer: pixel drawing, text rendering, scaling, braille chars
  font.rs            - Built-in 8x16 bitmap font
  input.rs           - PS/2 keyboard and mouse driver
  desktop.rs         - Desktop environment, window manager, apps (text editor, calc, etc.)
  bad_apple.rs       - Bad Apple video player (braille frame decoder)
  bad_apple_frames.rs- Pre-encoded Bad Apple animation frames
  blackhole_art.txt  - Blackhole ASCII art (braille) for the title screen
  vga.rs             - VGA text mode definitions (reserved for future use)
tools/
  process_badapple.py- Python script to encode Bad Apple frames into braille data
linker.ld            - Higher-half kernel linker script
limine.conf          - Limine bootloader configuration
Cargo.toml           - Rust project manifest
run.bat              - Build and run script (QEMU)
build.bat            - Build only script
```

## Architecture

- **Bootloader**: Limine (BIOS mode)
- **Kernel base address**: `0xFFFFFFFF80000000` (higher-half)
- **Display**: Direct framebuffer rendering via Limine framebuffer request
- **Debug output**: Serial port COM1 (x86 port I/O)
- **Language**: Rust (`no_std`, `no_main`)

## License

No license specified.