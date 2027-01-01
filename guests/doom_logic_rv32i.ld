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
  } :data

  .data ALIGN(4) : {
    *(.data .data.* .sdata .sdata.*)
  } :data

  .bss ALIGN(4) (NOLOAD) : {
    *(.bss .bss.* .sbss .sbss.* COMMON)
  } :data

  /DISCARD/ : {
    *(.eh_frame .eh_frame.* .comment .note.*)
  }
}
