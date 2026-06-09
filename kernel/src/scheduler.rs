use core::cell::Cell;

#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ThreadState {
    Ready = 0,
    Running = 1,
    Blocked = 2,
    Dead = 3,
}

#[derive(Debug, Clone, Copy)]
pub struct Thread {
    pub id: u32,
    pub state: ThreadState,
    pub priority: u8,
    // CPU reg storage for context switch
    pub stack_pointer: u64,
    pub program_counter: u64,
}

pub struct Scheduler {
    threads: [Option<Thread>; 256],
    current_thread: Cell<u32>,
    next_tid: u32,
}

static mut SCHEDULER: Option<Scheduler> = None;

impl Scheduler {
    fn new() -> Self {
        Scheduler {
            threads: [None; 256],
            current_thread: Cell::new(0),
            next_tid: 1,
        }
    }

    pub fn create_thread(&mut self, _stack_base: u64) -> u32 {
        let tid = self.next_tid;
        self.next_tid += 1;

        // TODO: Setup thread
        tid
    }

    pub fn schedule(&mut self) {
        // TODO: Impl scheduler
    }

    pub fn current_thread(&self) -> u32 {
        self.current_thread.get()
    }
}

pub fn init() {
    unsafe {
        SCHEDULER = Some(Scheduler::new());
    }
}

pub fn schedule() {
    unsafe {
        if let Some(ref mut sched) = SCHEDULER {
            sched.schedule();
        }
    }
}

pub fn create_thread(stack_base: u64) -> u32 {
    unsafe {
        if let Some(ref mut sched) = SCHEDULER {
            sched.create_thread(stack_base)
        } else {
            0
        }
    }
}

pub mod context {
    // TODO: Context switching
}
