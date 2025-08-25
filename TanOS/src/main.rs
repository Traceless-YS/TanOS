#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

extern crate alloc;

mod allocator;
mod gdt;
mod interrupts;
mod memory;
mod vga_buffer;
mod syscall;
mod process;
mod fs;
mod net;

use core::panic::PanicInfo;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("Kernel Panic: {}", info);
    loop {}
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    println!("Tanos Kernel Initializing...");

    // Initialize core subsystems
    gdt::init();
    interrupts::init_idt();
    unsafe { interrupts::PICS.lock().initialize() };
    
    // Initialize heap allocator
    // Note: In a real implementation, we'd initialize memory mapping first
    // For now, we'll use a simple static approach
    
    // Initialize filesystem
    fs::init_filesystem();
    
    // Initialize network stack
    let mut net_stack = net::NETWORK_STACK.lock();
    net_stack.local_ip = [192, 168, 1, 100];
    
    // Enable interrupts
    x86_64::instructions::interrupts::enable();

    println!("Tanos Kernel Ready!");
    println!("- Process Management: Available");
    println!("- Filesystem: Initialized");
    println!("- Network Stack: Ready");
    println!("- IP Address: {}", net::ip_to_string(net_stack.local_ip));
    println!("Type numbers to test keyboard input...");
    
    // Create a demo process
    let mut pm = process::PROCESS_MANAGER.lock();
    let pid = pm.create_process(x86_64::VirtAddr::new(0x1000));
    println!("Created demo process with PID: {}", pid);
    
    // Demo network socket creation
    match net_stack.create_socket(net::Protocol::TCP, 8080) {
        Ok(socket_id) => println!("Created TCP socket on port 8080 (ID: {})", socket_id),
        Err(e) => println!("Failed to create socket: {}", e),
    }
    
    loop {
        x86_64::instructions::hlt();
    }
}