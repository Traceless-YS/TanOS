use x86_64::structures::paging::PageTableFlags;
use x86_64::VirtAddr;
use alloc::vec::Vec;
use spin::Mutex;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum ProcessState {
    Running = 0,
    Ready = 1,
    Blocked = 2,
    Zombie = 3,
}

pub struct ProcessControlBlock {
    pub pid: u32,
    pub state: ProcessState,
    pub context: ProcessContext,
    pub memory_map: MemoryMap,
}

pub struct ProcessContext {
    pub rip: u64,
    pub rsp: u64,
    pub registers: [u64; 16],
}

pub struct MemoryMap {
    pub code_start: VirtAddr,
    pub code_end: VirtAddr,
    pub data_start: VirtAddr,
    pub data_end: VirtAddr,
    pub stack_start: VirtAddr,
    pub stack_end: VirtAddr,
}

pub struct ProcessManager {
    processes: Vec<ProcessControlBlock>,
    current_pid: u32,
}

impl ProcessManager {
    pub fn new() -> Self {
        Self {
            processes: Vec::new(),
            current_pid: 0,
        }
    }

    pub fn create_process(&mut self, entry_point: VirtAddr) -> u32 {
        let pid = self.allocate_pid();
        let process = ProcessControlBlock {
            pid,
            state: ProcessState::Ready,
            context: ProcessContext {
                rip: entry_point.as_u64(),
                rsp: 0x8000, // Default stack pointer
                registers: [0; 16],
            },
            memory_map: MemoryMap {
                code_start: VirtAddr::new(0x400000),
                code_end: VirtAddr::new(0x500000),
                data_start: VirtAddr::new(0x600000),
                data_end: VirtAddr::new(0x700000),
                stack_start: VirtAddr::new(0x8000),
                stack_end: VirtAddr::new(0x10000),
            },
        };
        
        self.processes.push(process);
        pid
    }

    pub fn schedule(&mut self) -> Option<&mut ProcessControlBlock> {
        // Simple round-robin scheduler
        for process in &mut self.processes {
            if process.state == ProcessState::Ready {
                process.state = ProcessState::Running;
                return Some(process);
            }
        }
        None
    }

    fn allocate_pid(&mut self) -> u32 {
        self.current_pid += 1;
        self.current_pid
    }
}

lazy_static! {
    pub static ref PROCESS_MANAGER: Mutex<ProcessManager> = Mutex::new(ProcessManager::new());
}