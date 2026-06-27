// ARM64 page table implementation for 4KB granules, 48-bit VA space
//
// Memory layout:
// - 4 levels of page tables (but we use levels 1-3 for 39-bit VA)
// - 512 entries per table (9 bits per level)
// - 4KB page size
// - Identity mapped: VA == PA (no translation)

/// Page table entry descriptor
/// Bits are layout according to ARMv8 spec (VMSA)
#[repr(transparent)]
#[derive(Debug, Clone, Copy)]
pub struct PageTableEntry(u64);

// Descriptor types
const DESC_TYPE_PAGE: u64 = 0b11; // 11 = page (L3) or block (L0-L2)
const DESC_TYPE_TABLE: u64 = 0b11; // 11 = table pointer

// Attributes
const DESC_VALID: u64 = 1 << 0; // Bit 0: Valid
const DESC_TABLE: u64 = 1 << 1; // Bit 1: Table/Block (only for L0-L2, 0=block, 1=table)
const DESC_ATTR_IDX_SHIFT: u64 = 2; // Bits 4:2 = Memory attribute index (MAIR index)
const DESC_NS: u64 = 1 << 5; // Bit 5: Non-secure (for Secure/Non-secure distinction)
const DESC_AP_SHIFT: u64 = 6; // Bits 7:6 = Access Permissions
const DESC_SH_SHIFT: u64 = 8; // Bits 9:8 = Shareability
const DESC_AF: u64 = 1 << 10; // Bit 10: Access Flag (set = accessed)
const DESC_NG: u64 = 1 << 11; // Bit 11: Not Global
const DESC_DBM: u64 = 1 << 51; // Bit 51: Dirty Bit Management (optional)
const DESC_CONT: u64 = 1 << 52; // Bit 52: Contiguous hint
const DESC_PXN: u64 = 1 << 53; // Bit 53: Privileged eXecute Never
const DESC_UXN: u64 = 1 << 54; // Bit 54: User eXecute Never

// AP values (Access Permissions)
const AP_KERN_RW: u64 = 0b00 << DESC_AP_SHIFT; // 00 = EL1 read/write, EL0 none
const AP_KERN_RO: u64 = 0b10 << DESC_AP_SHIFT; // 10 = EL1 read-only, EL0 none

// Shareability
const SH_INNER: u64 = 0b11 << DESC_SH_SHIFT; // 11 = inner shareable (between cores)
const SH_OUTER: u64 = 0b10 << DESC_SH_SHIFT; // 10 = outer shareable
const SH_NONE: u64 = 0b00 << DESC_SH_SHIFT; // 00 = non-shareable

// Memory attribute indices (MAIR entries, see init_mair)
pub const ATTR_DEVICE: u64 = 0; // Index 0: Device memory (nGnRnE)
pub const ATTR_NORMAL: u64 = 1; // Index 1: Normal cacheable memory

impl PageTableEntry {
    /// Const empty entry for static initialization
    pub const EMPTY: Self = PageTableEntry(0);

    /// Create an empty (invalid) entry
    pub fn empty() -> Self {
        PageTableEntry(0)
    }

    /// Create a table descriptor pointing to the next level
    /// addr: physical address of the next level table (must be 4KB-aligned)
    pub fn table(addr: usize) -> Self {
        let entry = (addr as u64) & 0xFFFF_FFFF_FFFF_F000  // Bits 47:12 = address
            | DESC_TABLE                                    // Bits 1:0 = 11 (table)
            | DESC_VALID; // Bit 0 = 1 (valid)
        PageTableEntry(entry)
    }

    /// Create a page descriptor (4KB page at L3)
    /// addr: physical address of the page (must be 4KB-aligned)
    /// attr_idx: memory attribute index (0=device, 1=normal)
    /// writable: if true, EL1 read-write; if false, EL1 read-only
    /// executable: if true, execute allowed; if false, UXN set
    pub fn page(addr: usize, attr_idx: u64, writable: bool, executable: bool) -> Self {
        let mut entry = (addr as u64) & 0xFFFF_FFFF_FFFF_F000  // Bits 47:12 = address
            | DESC_TYPE_PAGE                                    // Bits 1:0 = 11 (page)
            | DESC_VALID                                        // Bit 0 = 1 (valid)
            | DESC_AF                                           // Bit 10 = 1 (accessed)
            | (attr_idx << DESC_ATTR_IDX_SHIFT)                 // Memory attribute index
            | SH_INNER; // Inner shareable

        // Access permissions
        if writable {
            entry |= AP_KERN_RW;
        } else {
            entry |= AP_KERN_RO;
        }

        // Execute permissions
        if !executable {
            entry |= DESC_UXN; // Disable user execute
            entry |= DESC_PXN; // Disable privileged execute
        }

        PageTableEntry(entry)
    }

    /// Create a block descriptor (2MB block at L2, 1GB at L1)
    /// addr: physical address of the block
    /// attr_idx: memory attribute index
    /// writable: access permissions
    /// executable: execute permissions
    pub fn block(addr: usize, attr_idx: u64, writable: bool, executable: bool) -> Self {
        let mut entry = (addr as u64) & 0xFFFF_FFFF_FFE0_0000  // For 2MB: bits 47:21
            | DESC_VALID                                        // Bit 0 = 1 (valid)
            | DESC_AF                                           // Bit 10 = 1 (accessed)
            | (attr_idx << DESC_ATTR_IDX_SHIFT)                 // Memory attribute index
            | SH_INNER; // Inner shareable

        // Note: bit 1 = 0 for block (bit 1 = 1 for table)
        // So don't set DESC_TABLE for block

        // Access permissions
        if writable {
            entry |= AP_KERN_RW;
        } else {
            entry |= AP_KERN_RO;
        }

        // Execute permissions
        if !executable {
            entry |= DESC_UXN;
            entry |= DESC_PXN;
        }

        PageTableEntry(entry)
    }

    /// Get the physical address stored in this entry (mask off attributes)
    pub fn address(&self) -> usize {
        (self.0 & 0xFFFF_FFFF_FFFF_F000) as usize
    }

    /// Check if entry is valid
    pub fn is_valid(&self) -> bool {
        (self.0 & DESC_VALID) != 0
    }
}

/// A single page table (512 entries = 4KB when each entry is 8 bytes)
#[repr(align(4096))]
pub struct PageTable {
    entries: [PageTableEntry; 512],
}

impl PageTable {
    /// Create an empty page table (all entries invalid)
    pub fn new() -> Self {
        PageTable {
            entries: [PageTableEntry::empty(); 512],
        }
    }

    /// Get a mutable reference to an entry
    pub fn entry_mut(&mut self, index: usize) -> &mut PageTableEntry {
        &mut self.entries[index]
    }

    /// Get an immutable reference to an entry
    pub fn entry(&self, index: usize) -> &PageTableEntry {
        &self.entries[index]
    }

    /// Get the physical address of this table
    pub fn as_phys(&self) -> usize {
        self as *const _ as usize
    }
}

/// Static page table storage (in BSS, so they don't consume program space)
static mut KERNEL_PUD: PageTable = PageTable {
    entries: [PageTableEntry::EMPTY; 512],
};
static mut KERNEL_PMD_KERNEL: PageTable = PageTable {
    entries: [PageTableEntry::EMPTY; 512],
};
static mut KERNEL_PMD_IO: PageTable = PageTable {
    entries: [PageTableEntry::EMPTY; 512],
};
static mut KERNEL_PMD_HEAP: PageTable = PageTable {
    entries: [PageTableEntry::EMPTY; 512],
};

/// Initialize and populate the page tables
pub fn init_page_tables() {
    unsafe {
        // Map kernel code/data (0x40000000 - 0x401FFFFF) using pmd_kernel
        {
            let mut va = 0x40000000;
            while va < 0x40200000 {
                let pud_idx = (va >> 30) & 0x1FF;
                let pmd_idx = (va >> 21) & 0x1FF;

                // Set PUD entry to point to KERNEL_PMD_KERNEL
                let pmd_pa = core::ptr::addr_of!(KERNEL_PMD_KERNEL) as usize;
                if KERNEL_PUD.entries[pud_idx].0 == 0 {
                    KERNEL_PUD.entries[pud_idx] = PageTableEntry::table(pmd_pa);
                }

                // Set PMD entry
                KERNEL_PMD_KERNEL.entries[pmd_idx] =
                    PageTableEntry::block(va, ATTR_NORMAL, true, true);
                va += 0x200000;
            }
        }

        // Map I/O regions (0x08000000 - 0x0A000000) using pmd_io
        {
            let mut va = 0x08000000;
            while va < 0x0A000000 {
                let pud_idx = (va >> 30) & 0x1FF;
                let pmd_idx = (va >> 21) & 0x1FF;

                // Set PUD entry to point to KERNEL_PMD_IO
                let pmd_pa = core::ptr::addr_of!(KERNEL_PMD_IO) as usize;
                if KERNEL_PUD.entries[pud_idx].0 == 0 {
                    KERNEL_PUD.entries[pud_idx] = PageTableEntry::table(pmd_pa);
                }

                // Set PMD entry
                KERNEL_PMD_IO.entries[pmd_idx] =
                    PageTableEntry::block(va, ATTR_DEVICE, true, false);
                va += 0x200000;
            }
        }

        // Map heap (0x40100000 - 0x80000000) using pmd_heap
        {
            let mut va = 0x40100000;
            while va < 0x80000000 {
                let pud_idx = (va >> 30) & 0x1FF;
                let pmd_idx = (va >> 21) & 0x1FF;

                // Set PUD entry to point to KERNEL_PMD_HEAP
                let pmd_pa = core::ptr::addr_of!(KERNEL_PMD_HEAP) as usize;
                if KERNEL_PUD.entries[pud_idx].0 == 0 {
                    KERNEL_PUD.entries[pud_idx] = PageTableEntry::table(pmd_pa);
                }

                // Set PMD entry
                KERNEL_PMD_HEAP.entries[pmd_idx] =
                    PageTableEntry::block(va, ATTR_NORMAL, true, true);
                va += 0x200000;
            }
        }
    }
}

/// Get the root page table physical address
pub fn get_root_pa() -> usize {
    core::ptr::addr_of!(KERNEL_PUD) as usize
}

/// Initialize MAIR_EL1 (Memory Attribute Indirection Register)
/// This defines the memory attributes for indices 0-7
pub fn init_mair() {
    use aarch64_cpu::registers::*;

    // Memory attribute encodings (MAIR format)
    // Device memory: 0000_0000 (nGnRnE)
    // Normal memory: 1111_1111 (cacheable write-back inner/outer)

    #[allow(clippy::eq_op)]
    #[allow(clippy::identity_op)]
    let mair = 0u64
        | (0x00 << 0)   // Index 0: Device nGnRnE
        | (0xFF << 8); // Index 1: Normal cacheable write-back

    MAIR_EL1.set(mair);
}

/// Initialize TCR_EL1 (Translation Control Register)
/// Controls page table traversal, address size, granule size, etc.
pub fn init_tcr() {
    use aarch64_cpu::registers::*;

    // TCR_EL1 format:
    // - T0SZ [5:0]: Size offset for TTBR0 (2^(64-T0SZ) addressable)
    //   T0SZ=25 → 2^39 = 512GB addressable (bits 38:0)
    // - TG0 [15:14]: Granule size for TTBR0 (00=4KB, 01=64KB, 10=16KB)
    // - SH0 [13:12]: Shareability (00=none, 01=outer, 11=inner)
    // - ORGN0 [11:10]: Outer cache policy
    // - IRGN0 [9:8]: Inner cache policy (11=write-back, 01=write-through)
    // - EPD0 [7]: Translation table walk disable (0=enabled)
    // - A1 [22]: ASID defined by TTBR1 (0=TTBR0)
    // - TBI0 [37]: Top byte ignored (0=not ignored)
    // - IPS [34:32]: Intermediate Physical Address size (for TTBR1 walk, we use TTBR0)

    #[allow(clippy::identity_op)]
    let tcr = 0u64
        | (25 << 0)        // T0SZ: 25 (64 - 25 = 39-bit VA)
        | (0b00 << 14)     // TG0: 00 = 4KB granule
        | (0b11 << 12)     // SH0: 11 = inner shareable
        | (0b11 << 10)     // ORGN0: 11 = write-back, transient
        | (0b11 << 8)      // IRGN0: 11 = write-back, transient
        | (0 << 7)         // EPD0: 0 = translation walk enabled
        | (0b010 << 32); // IPS: 010 = 40-bit IPA (1TB)

    TCR_EL1.set(tcr);
}

/// Enable the MMU and cache
pub fn enable_mmu() {
    use aarch64_cpu::registers::*;

    let root_pa = get_root_pa();

    // Set TTBR0_EL1 to point to the root page table
    TTBR0_EL1.set(root_pa as u64);

    // Ensure all prior memory operations complete
    unsafe {
        core::arch::asm!("isb", options(nostack, nomem));
    }

    // Enable MMU, caching, and instruction cache
    let mut sctlr = SCTLR_EL1.get();
    sctlr |= 1 << 0; // M: MMU enable
    sctlr |= 1 << 2; // C: Data cache enable
    sctlr |= 1 << 12; // I: Instruction cache enable
    sctlr |= 1 << 3; // SA: Stack alignment check
    SCTLR_EL1.set(sctlr);

    // Instruction synchronization barrier to ensure MMU is on
    unsafe {
        core::arch::asm!("isb", options(nostack, nomem));
    }
}
