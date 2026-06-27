use core::arch::asm;

pub fn init() {
    unsafe {
        // Enable FP and SIMD at EL1 and EL0
        asm!(
            "mrs x0, CPACR_EL1",
            "orr x0, x0, #(3 << 20)",
            "msr CPACR_EL1, x0",
            out("x0") _,
        );
    }
}

pub fn halt() -> ! {
    loop {
        unsafe {
            asm!("wfi");
        }
    }
}

#[allow(dead_code)]
pub mod registers {
    use core::arch::asm;

    pub fn read_mpidr_el1() -> u64 {
        let value: u64;
        unsafe { asm!("mrs {}, mpidr_el1", out(reg) value) };
        value
    }

    pub fn read_midr_el1() -> u64 {
        let value: u64;
        unsafe { asm!("mrs {}, midr_el1", out(reg) value) };
        value
    }

    pub fn read_sp_el1() -> u64 {
        let value: u64;
        unsafe { asm!("mov {}, sp", out(reg) value) };
        value
    }
}
