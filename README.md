# DoomedOS

A from-scratch operating system written in Rust.

## Overview

DoomedOS is a bare-metal x86_64 operating system that boots via the Limine bootloader. It features direct framebuffer text rendering with a built-in bitmap font and serial port debug output.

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
  vga.rs        - VGA text mode definitions (unused, reserved for future use)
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