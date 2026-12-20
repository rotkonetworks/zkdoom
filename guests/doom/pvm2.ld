/* Section order nub-linker expects: read-only data (incl. .data.rel.ro) first, then code,
 * then writable data, each page-aligned. The image base is the stack size. */
SECTIONS {
  . = 0x100000;
  .rodata : { *(.rodata .rodata.* .srodata .srodata.*) *(.data.rel.ro .data.rel.ro.*) }
  . = ALIGN(4096);
  .text : { *(.text .text.*) }
  . = ALIGN(4096);
  .data : { *(.data .data.* .sdata .sdata.*) }
  .nub.endpoints : { KEEP(*(.nub.endpoints)) }
  .bss : { *(.bss .bss.* .sbss .sbss.* COMMON) }
}
