pub mod paging;

pub struct MemoryManager {
    heap_start: usize,
    heap_end: usize,
    heap_current: usize,
}

static mut MEMORY_MANAGER: Option<MemoryManager> = None;

impl MemoryManager {
    fn new() -> Self {
        let heap_start = 0x40100000;
        let heap_end = 0x80000000;

        MemoryManager {
            heap_start,
            heap_end,
            heap_current: heap_start,
        }
    }

    fn alloc(&mut self, size: usize, _align: usize) -> Option<*mut u8> {
        let ptr = self.heap_current as *mut u8;

        if self.heap_current + size > self.heap_end {
            return None;
        }

        self.heap_current += size;
        Some(ptr)
    }

    fn free(&mut self, _ptr: *mut u8, _size: usize) {
        // TODO: Implement once proper allocator
    }

    pub fn stats(&self) -> (usize, usize, usize) {
        (self.heap_start, self.heap_current, self.heap_end)
    }
}

pub fn init() {
    use crate::println;

    println!("[*] Setting up page tables...");

    // Initialize MAIR and TCR
    paging::init_mair();
    paging::init_tcr();

    // Initialize global page tables
    println!("[*] Mapping kernel code/data...");
    paging::init_page_tables();

    // Enable MMU
    println!("[*] Enabling MMU...");
    paging::enable_mmu();

    println!("[*] MMU enabled!");

    // Initialize heap allocator
    unsafe {
        MEMORY_MANAGER = Some(MemoryManager::new());
    }

    println!("[*] Allocator initialized!");
}

pub fn alloc(size: usize, align: usize) -> Option<*mut u8> {
    unsafe {
        if let Some(ref mut mm) = MEMORY_MANAGER {
            mm.alloc(size, align)
        } else {
            None
        }
    }
}

pub fn free(ptr: *mut u8, size: usize) {
    unsafe {
        if let Some(ref mut mm) = MEMORY_MANAGER {
            mm.free(ptr, size);
        }
    }
}

pub fn stats() -> (usize, usize, usize) {
    unsafe {
        if let Some(ref mm) = MEMORY_MANAGER {
            mm.stats()
        } else {
            (0, 0, 0)
        }
    }
}
