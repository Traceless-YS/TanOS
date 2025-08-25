use spin::Mutex;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Debug, Clone)]
pub struct Inode {
    pub ino: u64,
    pub size: u64,
    pub blocks: u64,
    pub file_type: FileType,
    pub permissions: u16,
    pub uid: u32,
    pub gid: u32,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileType {
    RegularFile = 1,
    Directory = 2,
    CharacterDevice = 3,
    BlockDevice = 4,
    FIFO = 5,
    Socket = 6,
    Symlink = 7,
}

#[derive(Debug, Clone)]
pub struct DirectoryEntry {
    pub ino: u64,
    pub name: String,
    pub file_type: FileType,
}

pub struct FileSystem {
    inodes: BTreeMap<u64, Inode>,
    next_ino: u64,
    root_inode: u64,
}

impl FileSystem {
    pub fn new() -> Self {
        let mut fs = Self {
            inodes: BTreeMap::new(),
            next_ino: 1,
            root_inode: 0,
        };
        
        // Create root directory
        let root_ino = fs.allocate_inode();
        fs.inodes.insert(root_ino, Inode {
            ino: root_ino,
            size: 0,
            blocks: 0,
            file_type: FileType::Directory,
            permissions: 0o755,
            uid: 0,
            gid: 0,
            data: Vec::new(),
        });
        
        fs.root_inode = root_ino;
        fs
    }

    pub fn create_file(&mut self, path: &str, data: Vec<u8>) -> Result<u64, &'static str> {
        let ino = self.allocate_inode();
        let inode = Inode {
            ino,
            size: data.len() as u64,
            blocks: (data.len() + 511) / 512,
            file_type: FileType::RegularFile,
            permissions: 0o644,
            uid: 0,
            gid: 0,
            data,
        };
        
        self.inodes.insert(ino, inode);
        
        // Add to parent directory
        self.add_to_directory(path, ino)?;
        
        Ok(ino)
    }

    pub fn read_file(&self, ino: u64) -> Result<&[u8], &'static str> {
        self.inodes.get(&ino)
            .map(|inode| inode.data.as_slice())
            .ok_or("File not found")
    }

    pub fn list_directory(&self, ino: u64) -> Result<Vec<DirectoryEntry>, &'static str> {
        // Simplified directory listing
        let mut entries = Vec::new();
        
        // Add current directory
        entries.push(DirectoryEntry {
            ino,
            name: ".".to_string(),
            file_type: FileType::Directory,
        });
        
        // Add parent directory
        if ino != self.root_inode {
            entries.push(DirectoryEntry {
                ino: self.root_inode,
                name: "..".to_string(),
                file_type: FileType::Directory,
            });
        }
        
        // Add all files (simplified)
        for (file_ino, inode) in &self.inodes {
            if *file_ino != ino {
                entries.push(DirectoryEntry {
                    ino: *file_ino,
                    name: format!("file{}", file_ino),
                    file_type: inode.file_type,
                });
            }
        }
        
        Ok(entries)
    }

    fn allocate_inode(&mut self) -> u64 {
        let ino = self.next_ino;
        self.next_ino += 1;
        ino
    }

    fn add_to_directory(&mut self, path: &str, ino: u64) -> Result<(), &'static str> {
        // Simplified directory entry addition
        Ok(())
    }
}

lazy_static! {
    pub static ref FILESYSTEM: Mutex<FileSystem> = Mutex::new(FileSystem::new());
}

// File system operations
pub fn init_filesystem() {
    let mut fs = FILESYSTEM.lock();
    // Create some initial files
    fs.create_file("/init", b"#!/bin/sh\necho \"Hello from TanOS\"".to_vec()).unwrap();
    fs.create_file("/readme", b"Welcome to TanOS - A Rust-based operating system".to_vec()).unwrap();
}