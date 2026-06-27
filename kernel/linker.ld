/* ARM64 linker script for QEMU virt machine
   QEMU loads kernel at 0x40000000 by default
   Memory layout:
   0x40000000 - 0x40100000: Kernel code/data (1MB)
   0x40100000 - 0x80000000: Heap/ramdisk space
*/

ENTRY(_start)

SECTIONS {
  . = 0x40000000;

  .text : {
    KEEP(*(.text.boot))
    *(.text .text.*)
  }

  .rodata : {
    *(.rodata .rodata.*)
  }

  .eh_frame_hdr : {
    *(.eh_frame_hdr)
  }

  .eh_frame : {
    *(.eh_frame)
  }

  .data : {
    *(.data .data.*)
  }

  .bss : {
    _bss_start = .;
    *(.bss .bss.*)
    *(COMMON)
    _bss_end = .;
  }

  /* Kernel stack — 64KB of NOLOAD space */
  .stack (NOLOAD) : {
    . = . + 0x10000;
  }
  _stack_end = .;

  _kernel_end = .;
  _ramdisk_start = 0x40100000;
  _ramdisk_end = 0x80000000;
  _heap_start = _ramdisk_start;
}
