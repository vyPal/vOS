use crate::println;
use core::ptr::{read_volatile, write_volatile};

const GICD_BASE: usize = 0x0800_0000;
const GICR_BASE: usize = 0x080A_0000;
const GICR_SGI_BASE: usize = 0x10000;

const GICD_CTLR: usize = 0x0000;
const GICD_TYPER: usize = 0x0004;
const GICD_IGROUPR: usize = 0x0080;
const GICD_IPRIORITYR: usize = 0x0400;

const GICR_WAKER: usize = 0x0014;
const GICR_WAKER_PSLEEP: u32 = 1 << 1;
const GICR_WAKER_CASLEEP: u32 = 1 << 2;

struct GicReg {
    base: *mut u32,
}

impl GicReg {
    fn read(&self, offset: usize) -> u32 {
        unsafe { read_volatile(self.base.byte_add(offset) as *const u32) }
    }
    fn write(&self, offset: usize, val: u32) {
        unsafe { write_volatile(self.base.byte_add(offset), val) }
    }
}

pub fn init() {
    use core::arch::asm;

    let dist = GicReg {
        base: GICD_BASE as *mut u32,
    };
    let redist = GicReg {
        base: GICR_BASE as *mut u32,
    };
    let redist_sgi = GicReg {
        base: (GICR_BASE + GICR_SGI_BASE) as *mut u32,
    };

    // Read TYPER to get number of interrupts
    let typer = dist.read(GICD_TYPER);
    let num_irqs = 32 * ((typer & 0x1F) + 1);
    println!("[GIC] {} interrupts supported", num_irqs);

    // Initialize distributor
    let mut ctlr = dist.read(GICD_CTLR);
    ctlr |= 0x3; // Enable Group 0 and Group 1
    ctlr |= 1 << 4; // Enable ARE (Affinity Routing)
    dist.write(GICD_CTLR, ctlr);

    // Configure SPIs as Group 1
    let spi_count = (num_irqs - 32).div_ceil(32) as usize;
    for i in 0..spi_count {
        dist.write(GICD_IGROUPR + i * 4, 0xFFFF_FFFF);
    }

    // Set SPI priorities
    for i in 0..((num_irqs - 32).div_ceil(4) as usize) {
        dist.write(GICD_IPRIORITYR + 32 + i * 4, 0xA0A0_A0A0);
    }

    // Initialize redistributor
    println!("[GIC] Waking redistributor...");

    // Wake up from sleep state
    let mut waker = redist.read(GICR_WAKER);
    waker &= !(GICR_WAKER_PSLEEP);
    redist.write(GICR_WAKER, waker);

    // Wait for wake (with timeout to prevent infinite loop)
    for _ in 0..10000 {
        let status = redist.read(GICR_WAKER);
        if (status & GICR_WAKER_CASLEEP) == 0 {
            break;
        }
    }

    // Configure PPI group
    redist_sgi.write(0x80, 0xFFFF_FFFF);

    // Set PPI priorities
    for offset in (0x400..0x420).step_by(4) {
        redist_sgi.write(offset, 0xA0A0_A0A0);
    }

    // Enable all PPIs
    redist_sgi.write(0x100, 0xFFFF_0000);

    // Configure CPU interface
    unsafe {
        // Enable system register interface
        let mut sre: u64;
        asm!("mrs {}, icc_sre_el1", out(reg) sre);
        sre |= (1 << 3) | 1;
        asm!("msr icc_sre_el1, {}", in(reg) sre);

        // Set priority mask
        asm!("msr icc_pmr_el1, {}", in(reg) 0xFFu64);

        // Set control register
        asm!("msr icc_ctlr_el1, {}", in(reg) 0u64);

        // Enable Group 1
        asm!("msr icc_igrpen1_el1, {}", in(reg) 1u64);

        // Synchronization barrier
        asm!("isb");
    }

    println!("[GIC] Initialized (GICv3)");
}

pub fn enable_ppi(intid: u32) {
    let redist = GicReg {
        base: GICR_BASE as *mut u32,
    };
    let redist_sgi = GicReg {
        base: (GICR_BASE + GICR_SGI_BASE) as *mut u32,
    };

    // Ensure redistributor is awake
    let mut waker = redist.read(GICR_WAKER);
    if (waker & GICR_WAKER_PSLEEP) != 0 {
        waker &= !(GICR_WAKER_PSLEEP);
        redist.write(GICR_WAKER, waker);
        for _ in 0..10000 {
            let status = redist.read(GICR_WAKER);
            if (status & GICR_WAKER_CASLEEP) == 0 {
                break;
            }
        }
    }

    // Set priority
    let reg_idx = intid / 4;
    let byte_idx = intid % 4;
    let reg_offset = 0x400 + (reg_idx as usize) * 4;

    let mut val = redist_sgi.read(reg_offset);
    let shift = byte_idx * 8;
    val = (val & !(0xFF << shift)) | (0x80 << shift);
    redist_sgi.write(reg_offset, val);

    // Enable PPI
    let bit = 1u32 << intid;
    redist_sgi.write(0x100, bit);

    println!("[GIC] Enabled PPI #{}", intid);
}
