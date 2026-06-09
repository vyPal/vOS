use core::cell::Cell;

#[repr(u32)]
#[derive(Debug, Clone, Copy)]
pub enum MessageType {
    TouchEvent = 0,
    RequestReply = 1,
    AsyncCallback = 2,
    WindowCommand = 3,
    FileOperation = 4,
}

#[derive(Debug, Clone, Copy)]
pub struct Message {
    pub sender_id: u32,
    pub receiver_id: u32,
    pub msg_type: MessageType,
    pub tag: u32,           // op identifier
    pub payload: [u8; 256], // Inline data
    pub payload_size: u16,
}

#[repr(C)]
pub struct TouchEvent {
    pub x: u16,
    pub y: u16,
    pub state: u8, // 0=pressed | 1=moved | 2=released
    pub timestamp: u64,
}

// Reference to other process
#[derive(Debug, Clone, Copy)]
pub struct Capability {
    pub target_id: u32,
    pub permissions: u32,
}

pub struct ProcessCapabilityTable {
    capabilities: [Option<Capability>; 256],
}

impl ProcessCapabilityTable {
    const fn new() -> Self {
        ProcessCapabilityTable {
            capabilities: [None; 256],
        }
    }

    pub fn add_capability(&mut self, cap: Capability) -> Option<u32> {
        for (i, slot) in self.capabilities.iter_mut().enumerate() {
            if slot.is_none() {
                *slot = Some(cap);
                return Some(i as u32);
            }
        }
        None
    }

    pub fn get_capability(&self, cap_id: u32) -> Option<&Capability> {
        self.capabilities
            .get(cap_id as usize)
            .and_then(|c| c.as_ref())
    }
}

pub struct IPCManager {
    // Per process
    message_queues: [MessageQueue; 256],
    capability_tables: [ProcessCapabilityTable; 256],
}

pub struct MessageQueue {
    messages: [Option<Message>; 32],
    head: Cell<u32>,
    tail: Cell<u32>,
}

impl MessageQueue {
    const fn new() -> Self {
        MessageQueue {
            messages: [None; 32],
            head: Cell::new(0),
            tail: Cell::new(0),
        }
    }

    pub fn enqueue(&mut self, msg: Message) -> bool {
        let next_tail = (self.tail.get() + 1) % 32;

        if next_tail == self.head.get() {
            return false;
        }

        self.messages[self.tail.get() as usize] = Some(msg);
        self.tail.set(next_tail);
        true
    }

    pub fn dequeue(&mut self) -> Option<Message> {
        if self.head.get() == self.tail.get() {
            return None;
        }

        let msg = self.messages[self.head.get() as usize].take();
        self.head.set((self.head.get() + 1) % 32);
        msg
    }
}

static mut IPC_MANAGER: Option<IPCManager> = None;

pub fn init() {
    unsafe {
        IPC_MANAGER = Some(IPCManager {
            message_queues: [const { MessageQueue::new() }; 256],
            capability_tables: [const { ProcessCapabilityTable::new() }; 256],
        })
    }
}

pub fn send_message(msg: Message) -> bool {
    unsafe {
        if let Some(ref mut ipc) = IPC_MANAGER {
            let receiver = msg.receiver_id as usize;
            if receiver < 256 {
                return ipc.message_queues[receiver].enqueue(msg);
            }
        }
    }
    false
}

pub fn receive_message(process_id: u32) -> Option<Message> {
    unsafe {
        if let Some(ref mut ipc) = IPC_MANAGER {
            let idx = process_id as usize;
            if idx < 256 {
                return ipc.message_queues[idx].dequeue();
            }
        }
    }
    None
}

pub fn create_capability(from_id: u32, to_id: u32, permissions: u32) -> Option<u32> {
    unsafe {
        if let Some(ref mut ipc) = IPC_MANAGER {
            let from_idx = from_id as usize;
            if from_idx < 256 {
                let cap = Capability {
                    target_id: to_id,
                    permissions,
                };
                return ipc.capability_tables[from_idx].add_capability(cap);
            }
        }
    }
    None
}
