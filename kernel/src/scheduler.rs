use core::arch::{asm, global_asm};
use core::ptr::{read_volatile, write_volatile};

#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ThreadState {
    Ready = 0,
    Running = 1,
    Blocked = 2,
    Dead = 3,
}

#[repr(C)]
#[derive(Debug, Clone)]
pub struct ThreadContext {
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
    pub sp: u64,
    pub pc: u64,
    pub pstate: u64,
    pub ttbr0: u64,
}

impl ThreadContext {
    pub fn new_kernel_thread(entry: fn() -> !, stack: u64, ttbr0: u64) -> Self {
        ThreadContext {
            x0: 0,
            x1: 0,
            x2: 0,
            x3: 0,
            x4: 0,
            x5: 0,
            x6: 0,
            x7: 0,
            x8: 0,
            x9: 0,
            x10: 0,
            x11: 0,
            x12: 0,
            x13: 0,
            x14: 0,
            x15: 0,
            x16: 0,
            x17: 0,
            x18: 0,
            x19: 0,
            x20: 0,
            x21: 0,
            x22: 0,
            x23: 0,
            x24: 0,
            x25: 0,
            x26: 0,
            x27: 0,
            x28: 0,
            x29: 0,
            x30: 0,
            sp: stack,
            pc: entry as u64,
            pstate: 0x345,
            ttbr0,
        }
    }
}

#[derive(Debug)]
pub struct Thread {
    pub id: u32,
    pub state: ThreadState,
    pub priority: u8,
    pub context: ThreadContext,
}

impl Thread {
    pub fn new_kernel_thread(id: u32, entry: fn() -> !, stack: u64, ttbr0: u64) -> Self {
        Thread {
            id,
            state: ThreadState::Ready,
            priority: 128,
            context: ThreadContext::new_kernel_thread(entry, stack, ttbr0),
        }
    }
}

pub struct Scheduler {
    threads: [Option<Thread>; 16],
    current_id: u32,
}

static mut SCHEDULER: Option<Scheduler> = None;
static mut TICKS: u64 = 0;

impl Scheduler {
    fn new() -> Self {
        const NONE: Option<Thread> = None;
        let buf = [NONE; 16];

        Scheduler {
            threads: buf,
            current_id: 0,
        }
    }

    pub fn add_thread(&mut self, thread: Thread) -> u32 {
        let tid = thread.id;
        self.threads[tid as usize] = Some(thread);
        tid
    }

    pub fn current_id(&self) -> u32 {
        unsafe { read_volatile(&self.current_id) }
    }

    pub fn set_current_id(&mut self, tid: u32) {
        unsafe { write_volatile(&mut self.current_id, tid) }
    }
}

pub fn init() {
    unsafe {
        SCHEDULER = Some(Scheduler::new());
        TICKS = 0;
    }
}

#[allow(static_mut_refs)]
pub fn register_thread(thread: Thread) -> u32 {
    let tid = thread.id;
    unsafe {
        if let Some(ref mut sched) = SCHEDULER {
            sched.add_thread(thread);
        }
    }
    tid
}

// ── Context switch in assembly ──
// x0 = pointer to OLD ThreadContext (where current register state goes)
// x1 = pointer to NEW ThreadContext (where new register state comes from)
//
// The caller is responsible for:
//   - Setting the old thread's state to Ready
//   - Setting the new thread's state to Running
//
// This routine:
//   1. Saves all x0-x30, SP, and LR (as resume PC) into the OLD context
//   2. Loads all x0-x30, SP, PC, TTBR0 from the NEW context
//   3. Switches TTBR0_EL1
//   4. Switches SP to the new thread's SP
//   5. Unmasks IRQs and branches to the new thread's PC

global_asm!(
    ".global switch_context",
    ".align 4",
    "switch_context:",
    // x0 = ptr to old ThreadContext (save current registers here)
    // x1 = ptr to new ThreadContext (load new registers from here)

    // Save original x0, x1 to stack (we need to stash them first)
    "  stp x0,  x1,  [sp, #-16]!",
    // Save x2..x30 to old context via x0
    "  stp x2,  x3,  [x0, #(2*8)]",
    "  stp x4,  x5,  [x0, #(4*8)]",
    "  stp x6,  x7,  [x0, #(6*8)]",
    "  stp x8,  x9,  [x0, #(8*8)]",
    "  stp x10, x11, [x0, #(10*8)]",
    "  stp x12, x13, [x0, #(12*8)]",
    "  stp x14, x15, [x0, #(14*8)]",
    "  stp x16, x17, [x0, #(16*8)]",
    "  stp x18, x19, [x0, #(18*8)]",
    "  stp x20, x21, [x0, #(20*8)]",
    "  stp x22, x23, [x0, #(22*8)]",
    "  stp x24, x25, [x0, #(24*8)]",
    "  stp x26, x27, [x0, #(26*8)]",
    "  stp x28, x29, [x0, #(28*8)]",
    "  str x30,      [x0, #(30*8)]",
    // Pop stashed x0, x1 and write them to old context
    "  ldp x2,  x3,  [sp], #16",
    "  str x2,       [x0, #(0*8)]",
    "  str x3,       [x0, #(1*8)]",
    // Save current SP to old context (now back to entry SP after the pop)
    "  mov x4, sp",
    "  str x4,       [x0, #(31*8)]",
    // pc (offset 32) is set by the caller (schedule()) before switch_context.
    // We do not overwrite it — the caller already stored the correct return
    // address there.
    // ── Now load the NEW context from x1 ──

    // Stash new SP, PC, TTBR0 from new context onto the stack
    // so they survive the upcoming register loads
    "  ldr x2,       [x1, #(31*8)]", // x2 = new SP
    "  ldr x3,       [x1, #(32*8)]", // x3 = new PC
    "  ldr x4,       [x1, #(34*8)]", // x4 = new TTBR0
    "  stp x2,  x3,  [sp, #-16]!",   // push SP(lo), PC(hi)
    "  stp x4,  xzr, [sp, #-16]!",   // push TTBR0(lo), pad(hi)
    // Load all general registers from new context
    "  ldp x2,  x3,  [x1, #(2*8)]",
    "  ldp x4,  x5,  [x1, #(4*8)]",
    "  ldp x6,  x7,  [x1, #(6*8)]",
    "  ldp x8,  x9,  [x1, #(8*8)]",
    "  ldp x10, x11, [x1, #(10*8)]",
    "  ldp x12, x13, [x1, #(12*8)]",
    "  ldp x14, x15, [x1, #(14*8)]",
    "  ldp x16, x17, [x1, #(16*8)]",
    "  ldp x18, x19, [x1, #(18*8)]",
    "  ldp x20, x21, [x1, #(20*8)]",
    "  ldp x22, x23, [x1, #(22*8)]",
    "  ldp x24, x25, [x1, #(24*8)]",
    "  ldp x26, x27, [x1, #(26*8)]",
    "  ldp x28, x29, [x1, #(28*8)]",
    "  ldr x30,      [x1, #(30*8)]",
    // Load x0, x1 LAST (x1 still holds context base ptr, needed until now)
    "  ldp x0,  x1,  [x1, #(0*8)]",
    // Pop TTBR0, then SP and PC from stack
    "  ldp x2,  xzr, [sp], #16", // x2 = TTBR0, discard pad
    "  msr TTBR0_EL1, x2",
    "  isb",
    "  ldp x2,  x3,  [sp], #16", // x2 = SP, x3 = PC
    // Set SP first, then unmask IRQs right before the branch.
    "  mov sp, x2",
    "  msr DAIFClr, #2",
    "  br x3",
);

unsafe extern "C" {
    fn switch_context(old_ctx: *mut ThreadContext, new_ctx: *const ThreadContext) -> !;
}

#[allow(static_mut_refs)]
pub fn schedule() {
    unsafe {
        // Capture the return address (LR) at the very beginning, before
        // any function calls overwrite x30.  The function prologue has
        // already saved LR to the stack but the register still holds it.
        let ret_addr: u64;
        asm!(
            "mov {}, x30",
            "msr DAIFSet, #2",
            out(reg) ret_addr,
            options(nomem, nostack)
        );
        let sched = SCHEDULER.as_mut().expect("scheduler not initialized");
        let next = (read_volatile(&sched.current_id) + 1) % 16;
        let mut tid = next;
        loop {
            let thread_ptr = sched.threads.as_ptr().add(tid as usize);
            if let Some(ref thread) = *thread_ptr {
                if thread.state == ThreadState::Ready {
                    let old_idx = read_volatile(&sched.current_id) as usize;
                    let old_ptr = sched.threads.as_mut_ptr().add(old_idx);

                    // Mark old thread Ready
                    if let Some(ref mut old) = *old_ptr {
                        old.state = ThreadState::Ready;
                    }

                    // Mark new thread Running
                    let new_ptr = sched.threads.as_mut_ptr().add(tid as usize);
                    if let Some(ref mut new) = *new_ptr {
                        new.state = ThreadState::Running;
                    }

                    write_volatile(&mut sched.current_id, tid);

                    let old_ctx_ptr = match &mut *old_ptr {
                        Some(t) => &mut t.context as *mut ThreadContext,
                        None => core::ptr::null_mut(),
                    };
                    let new_ctx_ptr = match &*new_ptr {
                        Some(t) => &t.context as *const ThreadContext,
                        None => core::ptr::null(),
                    };

                    if !old_ctx_ptr.is_null() && !new_ctx_ptr.is_null() {
                        // Set the correct resume PC so the old thread returns
                        // directly to its caller, not into the middle of schedule().
                        (*old_ctx_ptr).pc = ret_addr;
                        switch_context(old_ctx_ptr, new_ctx_ptr);
                    }
                }
            }
            tid = (tid + 1) % 16;
            if tid == next {
                break;
            }
        }
        asm!("msr DAIFClr, #2", options(nomem, nostack));
        asm!("wfi", options(nomem, nostack));
    }
}

pub fn ticks() {
    unsafe {
        TICKS += 1;
        if TICKS.is_multiple_of(10) {
            crate::log(".");
        }
    }
}

pub fn create_thread(thread: Thread) -> u32 {
    register_thread(thread)
}

/// Called from timer IRQ handler to potentially preempt the current thread.
/// Copies the interrupted ExceptionContext ↔ ThreadContext field by field,
/// reading the real interrupted SP from IRQ frame slot 34 (the intr_sp)
/// and writing the new thread's SP to the same slot for the IRQ epilogue.
#[allow(static_mut_refs)]
pub fn try_preempt(exc_frame: &mut crate::exceptions::ExceptionContext) {
    if (exc_frame.spsr_el1 & (1 << 7)) != 0 {
        return;
    }

    unsafe {
        if let Some(ref mut sched) = SCHEDULER {
            let current = read_volatile(&sched.current_id) as usize;
            if current >= 16 {
                return;
            }
            let next = ((current as u32) + 1) % 16;

            let mut tid = next;
            loop {
                if let Some(ref thread) = sched.threads[tid as usize] {
                    if thread.state == ThreadState::Ready {
                        if let Some(ref mut old) = sched.threads[current] {
                            // Save ExceptionContext → old ThreadContext (field by field)
                            let ctx = &*exc_frame;
                            old.context.x0 = ctx.x0;
                            old.context.x1 = ctx.x1;
                            old.context.x2 = ctx.x2;
                            old.context.x3 = ctx.x3;
                            old.context.x4 = ctx.x4;
                            old.context.x5 = ctx.x5;
                            old.context.x6 = ctx.x6;
                            old.context.x7 = ctx.x7;
                            old.context.x8 = ctx.x8;
                            old.context.x9 = ctx.x9;
                            old.context.x10 = ctx.x10;
                            old.context.x11 = ctx.x11;
                            old.context.x12 = ctx.x12;
                            old.context.x13 = ctx.x13;
                            old.context.x14 = ctx.x14;
                            old.context.x15 = ctx.x15;
                            old.context.x16 = ctx.x16;
                            old.context.x17 = ctx.x17;
                            old.context.x18 = ctx.x18;
                            old.context.x19 = ctx.x19;
                            old.context.x20 = ctx.x20;
                            old.context.x21 = ctx.x21;
                            old.context.x22 = ctx.x22;
                            old.context.x23 = ctx.x23;
                            old.context.x24 = ctx.x24;
                            old.context.x25 = ctx.x25;
                            old.context.x26 = ctx.x26;
                            old.context.x27 = ctx.x27;
                            old.context.x28 = ctx.x28;
                            old.context.x29 = ctx.x29;
                            old.context.x30 = ctx.x30;
                            old.context.pc = ctx.elr_el1;
                            old.context.pstate = ctx.spsr_el1;
                            // Read the real SP from slot 34 (intr_sp),
                            // NOT from ctx.sp which is slot 31 (garbage).
                            let real_sp_ptr = (exc_frame
                                as *const crate::exceptions::ExceptionContext
                                as *const u8)
                                .add(34 * 8);
                            old.context.sp = read_volatile(real_sp_ptr as *const u64);
                            let ttbr0: u64;
                            asm!("mrs {}, TTBR0_EL1", out(reg) ttbr0);
                            old.context.ttbr0 = ttbr0;
                            old.state = ThreadState::Ready;
                        }

                        if let Some(ref mut new) = sched.threads[tid as usize] {
                            // Load new ThreadContext → ExceptionContext (field by field)
                            let t = &new.context;
                            exc_frame.x0 = t.x0;
                            exc_frame.x1 = t.x1;
                            exc_frame.x2 = t.x2;
                            exc_frame.x3 = t.x3;
                            exc_frame.x4 = t.x4;
                            exc_frame.x5 = t.x5;
                            exc_frame.x6 = t.x6;
                            exc_frame.x7 = t.x7;
                            exc_frame.x8 = t.x8;
                            exc_frame.x9 = t.x9;
                            exc_frame.x10 = t.x10;
                            exc_frame.x11 = t.x11;
                            exc_frame.x12 = t.x12;
                            exc_frame.x13 = t.x13;
                            exc_frame.x14 = t.x14;
                            exc_frame.x15 = t.x15;
                            exc_frame.x16 = t.x16;
                            exc_frame.x17 = t.x17;
                            exc_frame.x18 = t.x18;
                            exc_frame.x19 = t.x19;
                            exc_frame.x20 = t.x20;
                            exc_frame.x21 = t.x21;
                            exc_frame.x22 = t.x22;
                            exc_frame.x23 = t.x23;
                            exc_frame.x24 = t.x24;
                            exc_frame.x25 = t.x25;
                            exc_frame.x26 = t.x26;
                            exc_frame.x27 = t.x27;
                            exc_frame.x28 = t.x28;
                            exc_frame.x29 = t.x29;
                            exc_frame.x30 = t.x30;
                            exc_frame.elr_el1 = t.pc;
                            exc_frame.spsr_el1 = t.pstate;
                            // Write the SP to slot 34 (intr_sp), NOT to ctx.sp (slot 31)
                            let intr_sp = (exc_frame as *mut crate::exceptions::ExceptionContext
                                as *mut u8)
                                .add(34 * 8) as *mut u64;
                            write_volatile(intr_sp, t.sp);

                            exc_frame.spsr_el1 &= !(1 << 7);
                            new.state = ThreadState::Running;
                        }

                        write_volatile(&mut sched.current_id, tid);
                        return;
                    }
                }
                tid = (tid + 1) % 16;
                if tid == next {
                    break;
                }
            }
        }
    }
}
