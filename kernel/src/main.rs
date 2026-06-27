#![no_std]
#![no_main]
#![allow(dead_code)]

use core::{fmt::Write, panic::PanicInfo};

mod boot;
mod cpu;
mod exceptions;
mod gicv3;
mod ipc;
mod memory;
mod scheduler;
mod timer;
mod uart;

static mut CONSOLE: Option<uart::Uart> = None;

struct Logger;
impl Write for Logger {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        unsafe {
            if let Some(ref mut uart) = CONSOLE {
                for byte in s.bytes() {
                    uart.put_byte(byte);
                }
            }
        }
        Ok(())
    }
}

#[macro_export]
macro_rules! println {
    () => {
        $crate::log("\n");
    };
    ($($arg:tt)*) => {{
        use core::fmt::Write;
        let _ = writeln!($crate::Logger, $($arg)*);
    }};
}

fn log(s: &str) {
    unsafe {
        if let Some(ref mut uart) = CONSOLE {
            for byte in s.bytes() {
                uart.put_byte(byte);
            }
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn main() -> ! {
    unsafe {
        CONSOLE = Some(uart::Uart::new());
        if let Some(ref mut uart) = CONSOLE {
            uart.init();
        }
    }

    println!("================================================");
    println!("vOS v0.1.0");
    println!("ARM64 - QEMU virt machine");
    println!("================================================");
    println!();

    // Initialize subsystems
    println!("[*] Initializing CPU...");
    cpu::init();

    println!("[*] Initializing exceptions...");
    exceptions::init();

    println!("[*] Initializing GIC...");
    gicv3::init();

    println!("[*] Initializing timer...");
    gicv3::enable_ppi(30);
    timer::init();
    timer::enable_interrupt();

    println!("[*] Initializing memory management...");
    memory::init();

    println!("[*] Initializing scheduler...");
    scheduler::init();

    println!("[*] Initializing IPC system...");
    ipc::init();

    const THREAD_STACK_SIZE: usize = 4096;
    let ttbr0 = memory::paging::get_root_pa() as u64;

    // Thread 0 = idle thread (initial context gets overwritten on first schedule)
    let idle_stack =
        memory::alloc(THREAD_STACK_SIZE, 0x1000).unwrap() as u64 + THREAD_STACK_SIZE as u64;
    let idle = scheduler::Thread::new_kernel_thread(0, idle_thread as fn() -> !, idle_stack, ttbr0);
    scheduler::create_thread(idle);

    // Thread 1 = test thread
    let test_stack =
        memory::alloc(THREAD_STACK_SIZE, 0x1000).unwrap() as u64 + THREAD_STACK_SIZE as u64;
    let test = scheduler::Thread::new_kernel_thread(1, test_thread as fn() -> !, test_stack, ttbr0);
    scheduler::create_thread(test);

    // Thread 2 = test thread
    let test_stack =
        memory::alloc(THREAD_STACK_SIZE, 0x1000).unwrap() as u64 + THREAD_STACK_SIZE as u64;
    let test2 =
        scheduler::Thread::new_kernel_thread(2, test_thread2 as fn() -> !, test_stack, ttbr0);
    scheduler::create_thread(test2);

    println!();
    println!("[+] Kernel initialization complete!");
    println!("[+] Unmasking interrupts...");
    println!();

    // Unmask IRQs (clear DAIF.I bit)
    unsafe {
        use core::arch::asm;
        asm!("msr DAIFClr, #2");
    }

    println!("[+] IRQs unmasked, starting main loop...");
    println!();

    loop {
        scheduler::schedule();
        unsafe {
            core::arch::asm!("msr DAIFClr, #2");
        }
    }
}

fn test_thread() -> ! {
    let mut i: u64 = 0;
    loop {
        i = i.wrapping_add(1);
        if i % 0x100 == 0 {
            crate::log("A");
        }
        if i % 0x10000 == 0 {
            scheduler::schedule();
        }
    }
}

fn test_thread2() -> ! {
    let mut i: u64 = 0;
    loop {
        i = i.wrapping_add(1);
        if i % 0x100 == 0 {
            crate::log("B");
        }
        if i % 0x10000 == 0 {
            scheduler::schedule();
        }
    }
}

fn idle_thread() -> ! {
    loop {
        scheduler::schedule();
        unsafe {
            core::arch::asm!("msr DAIFClr, #2");
        }
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!();
    println!("======== KERNEL PANIC ========");
    if let Some(location) = info.location() {
        println!("Location: {}:{}", location.file(), location.line());
    }
    println!("Message: {}", info.message());
    println!("==============================");
    println!();

    loop {}
}
