#![allow(dead_code)]

#[derive(Debug, Clone, Copy)]
#[repr(u64)]
pub enum Syscall {
    Read = 0,
    Write = 1,
    Open = 2,
    Close = 3,
    Exit = 60,
}

impl Syscall {
    pub fn from_u64(num: u64) -> Option<Self> {
        match num {
            0 => Some(Syscall::Read),
            1 => Some(Syscall::Write),
            2 => Some(Syscall::Open),
            3 => Some(Syscall::Close),
            60 => Some(Syscall::Exit),
            _ => None,
        }
    }
}

pub fn handle_syscall(syscall_num: u64, arg1: u64, arg2: u64, arg3: u64) -> u64 {
    if let Some(syscall) = Syscall::from_u64(syscall_num) {
        match syscall {
            Syscall::Write => {
                // 简单的write系统调用实现
                let ptr = arg1 as *const u8;
                let len = arg2 as usize;
                unsafe {
                    for i in 0..len {
                        let byte = *ptr.add(i);
                        if byte == b'\n' {
                            println!();
                        } else {
                            print!("{}", byte as char);
                        }
                    }
                }
                len as u64
            }
            Syscall::Exit => {
                println!("Process exited with code: {}", arg1);
                0
            }
            _ => {
                println!("Unimplemented syscall: {:?}", syscall);
                0
            }
        }
    } else {
        println!("Unknown syscall: {}", syscall_num);
        0
    }
}