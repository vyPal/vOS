use core::arch::asm;

const TICK_MS: u64 = 10; // 10ms timer ticks

pub fn init() {
    // Get timer frequency
    let freq: u64;
    unsafe {
        asm!("mrs {}, CNTFRQ_EL0", out(reg) freq);
        asm!("isb", options(nostack, nomem));
    }

    let interval = freq * TICK_MS / 1000;
    crate::println!(
        "[TIMER] Frequency: {} Hz, tick interval: {} ticks",
        freq,
        interval
    );

    // Set timer value (countdown)
    unsafe {
        asm!("msr CNTP_TVAL_EL0, {}", in(reg) interval);
        asm!("isb", options(nostack, nomem));
    }

    // Enable timer (bit 0 = ENABLE, bit 1 = IMASK)
    // Set ENABLE=1, IMASK=0 (interrupt enabled)
    unsafe {
        asm!("msr CNTP_CTL_EL0, {}", in(reg) 1u64);
        asm!("isb", options(nostack, nomem));
    }

    crate::println!("[TIMER] Timer initialized");
}

pub fn enable_interrupt() {
    // Timer should already be enabled from init()
    // This is just a hook for completeness
    unsafe {
        asm!("msr CNTP_CTL_EL0, {}", in(reg) 1u64);
        asm!("isb", options(nostack, nomem));
    }
}

pub fn tick() {
    // Reload the timer for the next tick
    let freq: u64;
    unsafe {
        asm!("mrs {}, CNTFRQ_EL0", out(reg) freq);
        asm!("isb", options(nostack, nomem));
    }

    let interval = freq * TICK_MS / 1000;
    unsafe {
        asm!("msr CNTP_TVAL_EL0, {}", in(reg) interval);
        asm!("isb", options(nostack, nomem));
        asm!("msr CNTP_CTL_EL0, {}", in(reg) 1u64);
        asm!("isb", options(nostack, nomem));
    }

    crate::scheduler::ticks();
}
