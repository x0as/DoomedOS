# DoomOS Makefile — Phase 1
# Requires: nightly rust, grub-mkrescue, xorriso, qemu

TARGET = x86_64-doomos
KERNEL = target/$(TARGET)/debug/doomos
ISO = doomos.iso
LINKER = linker.ld

# Build the kernel
.PHONY: build
build:
	cargo build --target $(TARGET)

# Build an ISO image with GRUB
.PHONY: iso
iso: build
	@mkdir -p isodir/boot/grub
	cp $(KERNEL) isodir/boot/doomos.bin
	cp grub.cfg isodir/boot/grub/grub.cfg
	grub-mkrescue -o $(ISO) isodir
	@echo "[OK] ISO created: $(ISO)"

# Run in QEMU
.PHONY: run
run: iso
	qemu-system-x86_64 -cdrom $(ISO) -serial stdio -m 128M

# Run with serial output for debugging
.PHONY: debug
debug: iso
	qemu-system-x86_64 -cdrom $(ISO) -serial stdio -m 128M -d int,cpu_reset -no-reboot

# Clean build artifacts
.PHONY: clean
clean:
	cargo clean
	rm -rf isodir $(ISO)