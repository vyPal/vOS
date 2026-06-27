use aarch64_cpu::registers::*;
use core::arch::global_asm;

use crate::{cpu::halt, println};

// ── Vector table (2KB aligned, 16 entries × 128 bytes) ──

global_asm!(
    ".align 11",
    ".global _vector_table",
    "_vector_table:",
    // Current EL with SP_EL0
    ".balign 128",
    "b _sync_current_el_sp0",
    ".balign 128",
    "b _irq_current_el_sp0",
    ".balign 128",
    "b _fiq_current_el_sp0",
    ".balign 128",
    "b _serror_current_el_sp0",
    // Current EL with SP_ELx
    ".balign 128",
    "b _sync_current_el_spx",
    ".balign 128",
    "b _irq_current_el_spx",
    ".balign 128",
    "b _fiq_current_el_spx",
    ".balign 128",
    "b _serror_current_el_spx",
    // Lower EL using AArch64 with SP_EL0
    ".balign 128",
    "b _sync_lower_el_sp0",
    ".balign 128",
    "b _irq_lower_el_sp0",
    ".balign 128",
    "b _fiq_lower_el_sp0",
    ".balign 128",
    "b _serror_lower_el_sp0",
    // Lower EL using AArch64 with SP_ELx
    ".balign 128",
    "b _sync_lower_el_spx",
    ".balign 128",
    "b _irq_lower_el_spx",
    ".balign 128",
    "b _fiq_lower_el_spx",
    ".balign 128",
    "b _serror_lower_el_spx",
);

// ── SYNC handler (current EL, SP_ELx) ──

global_asm!(
    ".global _sync_current_el_spx",
    "_sync_current_el_spx:",
    "  mov x16, sp",
    "  sub sp, sp, #(35 * 8)",
    "  stp x0,  x1,  [sp, #(0 * 8)]",
    "  stp x2,  x3,  [sp, #(2 * 8)]",
    "  stp x4,  x5,  [sp, #(4 * 8)]",
    "  stp x6,  x7,  [sp, #(6 * 8)]",
    "  stp x8,  x9,  [sp, #(8 * 8)]",
    "  stp x10, x11, [sp, #(10 * 8)]",
    "  stp x12, x13, [sp, #(12 * 8)]",
    "  stp x14, x15, [sp, #(14 * 8)]",
    "  stp x16, x17, [sp, #(16 * 8)]",
    "  stp x18, x19, [sp, #(18 * 8)]",
    "  stp x20, x21, [sp, #(20 * 8)]",
    "  stp x22, x23, [sp, #(22 * 8)]",
    "  stp x24, x25, [sp, #(24 * 8)]",
    "  stp x26, x27, [sp, #(26 * 8)]",
    "  stp x28, x29, [sp, #(28 * 8)]",
    "  str x30,      [sp, #(30 * 8)]",
    "  str x16,      [sp, #(34 * 8)]",
    "  mrs x0, ELR_EL1",
    "  str x0,      [sp, #(32 * 8)]",
    "  mrs x0, SPSR_EL1",
    "  str x0,      [sp, #(33 * 8)]",
    "  mov x0, sp",
    "  bl  handle_sync_exception",
    // Sync handler halts on exceptions, so restore is never reached
    "  ldr x0,      [sp, #(33 * 8)]",
    "  msr SPSR_EL1, x0",
    "  ldr x0,      [sp, #(32 * 8)]",
    "  msr ELR_EL1, x0",
    "  ldp x0,  x1,  [sp, #(0 * 8)]",
    "  ldp x2,  x3,  [sp, #(2 * 8)]",
    "  ldp x4,  x5,  [sp, #(4 * 8)]",
    "  ldp x6,  x7,  [sp, #(6 * 8)]",
    "  ldp x8,  x9,  [sp, #(8 * 8)]",
    "  ldp x10, x11, [sp, #(10 * 8)]",
    "  ldp x12, x13, [sp, #(12 * 8)]",
    "  ldp x14, x15, [sp, #(14 * 8)]",
    "  ldp x16, x17, [sp, #(16 * 8)]",
    "  ldp x18, x19, [sp, #(18 * 8)]",
    "  ldp x20, x21, [sp, #(20 * 8)]",
    "  ldp x22, x23, [sp, #(22 * 8)]",
    "  ldp x24, x25, [sp, #(24 * 8)]",
    "  ldp x26, x27, [sp, #(26 * 8)]",
    "  ldp x28, x29, [sp, #(28 * 8)]",
    "  ldr x30,      [sp, #(30 * 8)]",
    "  ldr x0,       [sp, #(34 * 8)]",
    "  mov sp, x0",
    "  eret",
);

// ── IRQ handler (current EL, SP_ELx) ──

global_asm!(
    ".global _irq_current_el_spx",
    "_irq_current_el_spx:",
    // Use x16 (IP0, caller-saved) to stash the interrupted SP.
    // We must NOT touch x19-x28 (callee-saved) before saving them.
    "  mov x16, sp",
    // Frame = 35 slots: x0-x30 (31), intr_sp (1), elr (1), spsr (1)
    // Slot 16 contains the original SP (not x16); x16 is caller-saved.
    "  sub sp, sp, #(35 * 8)",
    "  stp x0,  x1,  [sp, #(0 * 8)]",
    "  stp x2,  x3,  [sp, #(2 * 8)]",
    "  stp x4,  x5,  [sp, #(4 * 8)]",
    "  stp x6,  x7,  [sp, #(6 * 8)]",
    "  stp x8,  x9,  [sp, #(8 * 8)]",
    "  stp x10, x11, [sp, #(10 * 8)]",
    "  stp x12, x13, [sp, #(12 * 8)]",
    "  stp x14, x15, [sp, #(14 * 8)]",
    "  stp x16, x17, [sp, #(16 * 8)]",
    "  stp x18, x19, [sp, #(18 * 8)]",
    "  stp x20, x21, [sp, #(20 * 8)]",
    "  stp x22, x23, [sp, #(22 * 8)]",
    "  stp x24, x25, [sp, #(24 * 8)]",
    "  stp x26, x27, [sp, #(26 * 8)]",
    "  stp x28, x29, [sp, #(28 * 8)]",
    "  str x30,      [sp, #(30 * 8)]",
    // Store interrupted SP at offset 34 (end of frame - 8)
    "  str x16,      [sp, #(34 * 8)]",
    "  mrs x0, ELR_EL1",
    "  str x0,      [sp, #(32 * 8)]",
    "  mrs x0, SPSR_EL1",
    "  str x0,      [sp, #(33 * 8)]",
    "  mov x0, sp",
    "  bl  handle_irq_exception",
    // Restore: SPSR, ELR
    "  ldr x0,      [sp, #(33 * 8)]",
    "  msr SPSR_EL1, x0",
    "  ldr x0,      [sp, #(32 * 8)]",
    "  msr ELR_EL1, x0",
    // Restore x0-x30
    "  ldp x0,  x1,  [sp, #(0 * 8)]",
    "  ldp x2,  x3,  [sp, #(2 * 8)]",
    "  ldp x4,  x5,  [sp, #(4 * 8)]",
    "  ldp x6,  x7,  [sp, #(6 * 8)]",
    "  ldp x8,  x9,  [sp, #(8 * 8)]",
    "  ldp x10, x11, [sp, #(10 * 8)]",
    "  ldp x12, x13, [sp, #(12 * 8)]",
    "  ldp x14, x15, [sp, #(14 * 8)]",
    "  ldp x16, x17, [sp, #(16 * 8)]",
    "  ldp x18, x19, [sp, #(18 * 8)]",
    "  ldp x20, x21, [sp, #(20 * 8)]",
    "  ldp x22, x23, [sp, #(22 * 8)]",
    "  ldp x24, x25, [sp, #(24 * 8)]",
    "  ldp x26, x27, [sp, #(26 * 8)]",
    "  ldp x28, x29, [sp, #(28 * 8)]",
    "  ldr x30,      [sp, #(30 * 8)]",
    // Restore SP from offset 34
    "  ldr x0,       [sp, #(34 * 8)]",
    "  mov sp, x0",
    "  eret",
);

// ── Stub handlers for all remaining vector entries ──

global_asm!(
    ".global _sync_current_el_sp0",
    "_sync_current_el_sp0:",
    "  b .",
    ".global _irq_current_el_sp0",
    "_irq_current_el_sp0:",
    "  b .",
    ".global _fiq_current_el_sp0",
    "_fiq_current_el_sp0:",
    "  b .",
    ".global _serror_current_el_sp0",
    "_serror_current_el_sp0:",
    "  b .",
    ".global _fiq_current_el_spx",
    "_fiq_current_el_spx:",
    "  b .",
    ".global _serror_current_el_spx",
    "_serror_current_el_spx:",
    "  b .",
    ".global _sync_lower_el_sp0",
    "_sync_lower_el_sp0:",
    "  b .",
    ".global _irq_lower_el_sp0",
    "_irq_lower_el_sp0:",
    "  b .",
    ".global _fiq_lower_el_sp0",
    "_fiq_lower_el_sp0:",
    "  b .",
    ".global _serror_lower_el_sp0",
    "_serror_lower_el_sp0:",
    "  b .",
    ".global _sync_lower_el_spx",
    "_sync_lower_el_spx:",
    "  b .",
    ".global _irq_lower_el_spx",
    "_irq_lower_el_spx:",
    "  b .",
    ".global _fiq_lower_el_spx",
    "_fiq_lower_el_spx:",
    "  b .",
    ".global _serror_lower_el_spx",
    "_serror_lower_el_spx:",
    "  b .",
);

// ── Saved register context ──
//
// Slot 16 (x16) contains the interrupted SP, NOT the original x16.
// x16 is caller-saved (IP0), so this is safe.  The real interrupted
// SP is also stored at slot 34 (beyond the struct, used by epilogue).
// Slot 31 (sp) is never written by the asm trampoline — it's garbage.

#[repr(C)]
pub struct ExceptionContext {
    pub x0: u64,
    pub x1: u64,
    pub x2: u64,
    pub x3: u64,
    pub x4: u64,
    pub x5: u64,
    pub x6: u64,
    pub x7: u64,
    pub x8: u64,
    pub x9: u64,
    pub x10: u64,
    pub x11: u64,
    pub x12: u64,
    pub x13: u64,
    pub x14: u64,
    pub x15: u64,
    pub x16: u64,
    pub x17: u64,
    pub x18: u64,
    pub x19: u64,
    pub x20: u64,
    pub x21: u64,
    pub x22: u64,
    pub x23: u64,
    pub x24: u64,
    pub x25: u64,
    pub x26: u64,
    pub x27: u64,
    pub x28: u64,
    pub x29: u64,
    pub x30: u64,
    pub sp: u64, // interrupted SP (saved by asm trampoline)
    pub elr_el1: u64,
    pub spsr_el1: u64,
}

// ── ESR decoding ──

#[derive(Debug)]
pub enum ExceptionClass {
    Synchronous(SynchronousKind),
    Irq,
}

#[derive(Debug)]
pub enum SynchronousKind {
    Brk(u16),
    Svc(u16),
    DataAbort,
    InstrAbort,
    UndefinedInstruction,
    Unknown,
}

pub fn decode_esr() -> Option<ExceptionClass> {
    let esr = ESR_EL1.get();
    let ec = (esr >> 26) & 0x3F;

    match ec {
        0x24 | 0x25 => Some(ExceptionClass::Synchronous(SynchronousKind::DataAbort)),
        0x20 | 0x21 => Some(ExceptionClass::Synchronous(SynchronousKind::InstrAbort)),
        0x3C => {
            let imm = ((esr >> 5) & 0xFFFF) as u16;
            Some(ExceptionClass::Synchronous(SynchronousKind::Brk(imm)))
        }
        0x15 => {
            let imm = ((esr >> 5) & 0xFFFF) as u16;
            Some(ExceptionClass::Synchronous(SynchronousKind::Svc(imm)))
        }
        0x00 => Some(ExceptionClass::Synchronous(
            SynchronousKind::UndefinedInstruction,
        )),
        _ => Some(ExceptionClass::Synchronous(SynchronousKind::Unknown)),
    }
}

fn read_icc_iar() -> u32 {
    // With GICv3, read from ICC_IAR1_EL1 system register
    let iar: u64;
    unsafe {
        core::arch::asm!("mrs {}, icc_iar1_el1", out(reg) iar);
    }
    iar as u32
}

fn write_icc_eoir(val: u32) {
    // With GICv3, write to ICC_EOIR1_EL1 system register
    unsafe {
        core::arch::asm!("msr icc_eoir1_el1, {}", in(reg) val as u64);
    }
}

// ── Rust exception handlers ──

#[unsafe(no_mangle)]
pub extern "C" fn handle_sync_exception(ctx: &mut ExceptionContext) {
    let class = decode_esr();
    let esr = ESR_EL1.get();
    let far = FAR_EL1.get();

    println!("[EXC] Sync exception: {:?}", class);
    println!("[EXC]   ELR={:#018x}  FAR={:#018x}", ctx.elr_el1, far);
    println!("[EXC]   SP={:#018x}   SPSR={:#018x}", ctx.sp, ctx.spsr_el1);
    println!("[EXC]   ESR={:#018x}", esr);
    halt();
}

#[unsafe(no_mangle)]
pub extern "C" fn handle_irq_exception(ctx: &mut ExceptionContext) {
    let iar = read_icc_iar();
    let intid = iar & 0x3FF;

    // Timer PPI #30 (physical timer)
    if intid == 30 {
        crate::timer::tick();
        crate::scheduler::try_preempt(ctx);
    } else if intid != 1023 {
        // Handle other interrupts (spurious = 1023)
    }

    write_icc_eoir(iar);
}

// ── Initialization ──

unsafe extern "C" {
    fn _vector_table();
}

pub fn init() {
    VBAR_EL1.set(_vector_table as *const () as u64);
}
