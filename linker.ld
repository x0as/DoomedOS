/* DoomedOS Linker Script — Phase 1 */
/* Uses Limine protocol with higher-half kernel */

ENTRY(_start)

SECTIONS {
    /* Link at higher-half address (canonical upper half) */
    . = 0xFFFFFFFF80000000;

    /* Code section — executable, read-only */
    .text ALIGN(4K) : {
        *(.text .text.*)
    } :text

    /* Read-only data */
    .rodata ALIGN(4K) : {
        *(.rodata .rodata.*)
    } :rodata

    /* Limine bootloader requests (read-only) */
    .limine_requests ALIGN(4K) : {
        __limine_requests_start = .;
        KEEP(*(.limine_requests))
        __limine_requests_end = .;
    } :rodata

    /* Initialized data — read-write */
    .data ALIGN(4K) : {
        *(.data .data.*)
    } :data

    /* Uninitialized data (BSS) — read-write */
    .bss ALIGN(4K) : {
        __bss_start = .;
        *(.bss .bss.*)
        *(COMMON)
        __bss_end = .;
    } :data
}

PHDRS {
    text    PT_LOAD FLAGS(5);   /* R-X: Read, Execute */
    rodata  PT_LOAD FLAGS(4);   /* R--: Read only */
    data    PT_LOAD FLAGS(6);   /* RW-: Read, Write */
}