use core::arch::global_asm;

global_asm!(
    ".section .text.boot",
    ".global _start",
    ".align 4",
    "_start:",
    "  ldr x0, =_kernel_end",
    "  mov sp, x0",
    "  ldr x0, =_bss_start",
    "  ldr x1, =_bss_end",
    "  cmp x0, x1",
    "  b.eq bss_done",
    "bss_clear:",
    "  str xzr, [x0]",
    "  add x0, x0, #8",
    "  cmp x0, x1",
    "  b.lt bss_clear",
    "bss_done:",
    "  bl main",
    "  b .",
);
