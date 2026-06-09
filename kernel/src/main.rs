#![no_std]
#![no_main]

use core::{fmt::Write, panic::PanicInfo};

mod boot;
mod cpu;
mod ipc;
mod memory;
mod scheduler;
mod uart;

static mut CONSOLE: Option<uart::UART> = None;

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
        CONSOLE = Some(uart::UART::new());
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

    println!("[*] Initializing memory management...");
    memory::init();

    println!("[*] Initializing scheduler...");
    scheduler::init();

    println!("[*] Initializing IPC system...");
    ipc::init();

    println!();
    println!("[+] Kernel initialization complete!");
    println!("[+] Starting main loop...");
    println!();

    loop {
        scheduler::schedule();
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
