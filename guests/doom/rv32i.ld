/*
 * RV32I ELF32 linker script for ligerito-vm:
 * - Single strictly R|X PT_LOAD segment at 0x0001_0000 (p_memsz == p_filesz).
 * - Separate R|W PT_LOAD segment for .rodata / .data / .bss at 0x0010_0000.
 */
ENTRY(_start)

PHDRS {
  text PT_LOAD FLAGS(5); /* R | X */
  data PT_LOAD FLAGS(6); /* R | W */
}

SECTIONS {
  . = 0x00010000;
  .text ALIGN(4) : {
    KEEP(*(.text.entry))
    *(.text .text.*)
  } :text

  . = 0x00100000;
  .rodata ALIGN(4) : {
    *(.rodata .rodata.* .srodata .srodata.*)
    *(.data.rel.ro .data.rel.ro.*)
  } :data

  .data ALIGN(4) : {
    *(.data .data.* .sdata .sdata.*)
  } :data

  .bss ALIGN(4) (NOLOAD) : {
    *(.bss .bss.* .sbss .sbss.* COMMON)
    . = ALIGN(4);
    __bss_end = .;
  } :data

  /DISCARD/ : {
    *(.eh_frame .eh_frame.* .comment .note.*)
  }
}
