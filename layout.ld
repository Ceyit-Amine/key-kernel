ENTRY(_start)
SECTIONS {
  . = 1M;
  .multiboot : { KEEP(*(.multiboot)) }
  .text ALIGN(4096) : { *(.text.boot) *(.text*) }
  .rodata ALIGN(4096) : { *(.rodata*) }
  .data ALIGN(4096) : { *(.data*) *(.got*) }
  .bss ALIGN(4096) : { *(.bss*) *(COMMON) }
  /DISCARD/ : { *(.eh_frame*) *(.comment*) *(.note*) }
}
