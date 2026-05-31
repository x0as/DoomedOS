# DoomedOS

An educational operating system written from scratch in Rust, built to understand how computers actually work at the lowest level.

## About

DoomedOS is a bare-metal x86_64 operating system designed as a hands-on learning project. Rather than reading about how operating systems work, DoomedOS is built by implementing every piece from the ground up -- bootloader interaction, memory management, hardware communication, display rendering, and eventually much more.

The goal is to demystify what happens between pressing the power button and seeing pixels on screen. Every component is written to be readable and understandable, not to be clever or optimized. DoomedOS is the kind of project where you learn by building the thing you're trying to study.

## Current State

DoomedOS currently boots via the Limine bootloader, initializes a framebuffer, and renders text directly to the screen using a built-in bitmap font. It also outputs debug information over serial port COM1.

## Roadmap

- Physical and virtual memory management (paging, frame allocator)
- Interrupt handling and keyboard input
- A simple shell
- Filesystem support
- User-space programs
- Process scheduling
- Networking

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
  main.rs       - Kernel entry point, Limine protocol, framebuffer rendering, serial I/O
  vga.rs        - VGA text mode definitions (reserved for future use)
linker.ld       - Higher-half kernel linker script with proper PHDR separation
limine.conf     - Limine bootloader configuration
Cargo.toml      - Rust project manifest
run.bat         - Build and run script
```

## Architecture

- **Bootloader**: Limine (BIOS mode)
- **Kernel base address**: `0xFFFFFFFF80000000` (higher-half)
- **Display**: Direct framebuffer rendering via Limine framebuffer request
- **Debug output**: Serial port COM1 (x86 port I/O)
- **Language**: Rust (`no_std`, `no_main`)

## License

No license specified.