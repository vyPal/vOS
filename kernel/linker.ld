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

  .data : {
    *(.data .data.*)
  }

  _bss_start = .;
  .bss : {
    *(.bss .bss.*)
    *(COMMON)
  }
  _bss_end = .;

  /* Ramdisk space starts after kernel */
  _kernel_end = .;
  _ramdisk_start = 0x40100000;
  _ramdisk_end = 0x80000000;
  _heap_start = _ramdisk_start;
}
