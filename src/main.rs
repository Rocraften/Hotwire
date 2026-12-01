#![no_std]
#![no_main]

mod vga_buffer;
use core::panic::PanicInfo;

const KERNEL_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Called whenever the program panics
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{info}");
    loop {}
}

/// Entry point for the kernel; called by the bootloader.
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    println!("Hotwire Initialized");

    println!();
    println!("version = {}", KERNEL_VERSION);
    println!("Built with Rust");

    loop {}
}