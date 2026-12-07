#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(hotwire_os::test_runner)]
#![reexport_test_harness_main = "test_main"]

use bootloader::{BootInfo, entry_point};
use core::panic::PanicInfo;
use hotwire_os::println;

const KERNEL_VERSION: &str = env!("CARGO_PKG_VERSION");

entry_point!(kernel_main);

/// Entry point for the kernel; called by the bootloader.
pub fn kernel_main(_boot_info: &'static BootInfo) -> ! {
    println!("Hotwire Initialized");

    println!();
    println!("version = {}", KERNEL_VERSION);
    println!("Built with Rust");

    hotwire_os::init();

    #[cfg(test)]
    test_main();

    println!("Kernel did not crash!");
    hotwire_os::hlt_loop();
}

/// Called whenever the Kernel panics
#[cfg(not(test))]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    hotwire_os::hlt_loop();
}

#[cfg(test)]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    hotwire_os::test_panic_handler(info)
}
