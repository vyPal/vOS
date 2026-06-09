use core::arch::asm;

pub fn init() {
    // TODO: Implement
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

    // Multiprocessor Affinity Register
    pub fn read_mpidr_el1() -> u64 {
        let value: u64;
        unsafe {
            asm!("mrs {}, mpidr_el1", out(reg) value);
        }
        value
    }

    // Main ID Register
    pub fn read_midr_el1() -> u64 {
        let value: u64;
        unsafe {
            asm!("mrs {}, midr_el1", out(reg) value);
        }
        value
    }

    // Stack pointer
    pub fn read_sp_el1() -> u64 {
        let value: u64;
        unsafe {
            asm!("mov {}, sp", out(reg) value);
        }
        value
    }
}
