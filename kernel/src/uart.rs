use core::ptr::{read_volatile, write_volatile};

pub struct UART {
    base: *mut u32,
}

const UART_BASE: usize = 0x0900_0000;
const UART_DR: usize = 0x00;
const UART_FR: usize = 0x18;
const UART_IBRD: usize = 0x24;
const UART_FBRD: usize = 0x28;
const UART_LCR_H: usize = 0x2C;
const UART_CR: usize = 0x30;

const UART_FR_TXFF: u32 = 1 << 5;
const UART_FR_RXFE: u32 = 1 << 4;

impl UART {
    pub fn new() -> Self {
        UART {
            base: UART_BASE as *mut u32,
        }
    }

    pub fn init(&mut self) {
        unsafe {
            let cr = (self.base as usize + UART_CR) as *mut u32;
            write_volatile(cr, 0);

            let ibrd = (self.base as usize + UART_IBRD) as *mut u32;
            write_volatile(ibrd, 13);

            let fbrd = (self.base as usize + UART_FBRD) as *mut u32;
            write_volatile(fbrd, 0);

            let lcr_h = (self.base as usize + UART_LCR_H) as *mut u32;
            write_volatile(lcr_h, (3 << 5) | (1 << 4));

            let cr = (self.base as usize + UART_CR) as *mut u32;
            write_volatile(cr, (1 << 0) | (1 << 8) | (1 << 9));
        }
    }

    pub fn put_byte(&mut self, byte: u8) {
        unsafe {
            let fr = (self.base as usize + UART_FR) as *const u32;
            while (read_volatile(fr) & UART_FR_TXFF) != 0 {
                core::hint::spin_loop();
            }

            let dr = (self.base as usize + UART_DR) as *mut u32;
            write_volatile(dr, byte as u32);
        }
    }

    pub fn _get_byte(&mut self) -> Option<u8> {
        unsafe {
            let fr = (self.base as usize + UART_FR) as *const u32;
            if (read_volatile(fr) & UART_FR_RXFE) == 0 {
                let dr = (self.base as usize + UART_DR) as *const u32;
                Some(read_volatile(dr) as u8)
            } else {
                None
            }
        }
    }
}
