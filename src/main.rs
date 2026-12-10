#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(hotwire_os::test_runner)]
#![reexport_test_harness_main = "test_main"]

use bootloader::{BootInfo, entry_point};
use core::panic::PanicInfo;
use hotwire_os::println;
use hotwire_os::task::{Task, executor::Executor, keyboard};
use hotwire_os::{
    allocator,
    memory::{self, BootInfoFrameAllocator},
};
use x86_64::VirtAddr;
extern crate alloc;

const KERNEL_VERSION: &str = env!("CARGO_PKG_VERSION");

entry_point!(kernel_main);

/// Entry point for the kernel; called by the bootloader.
pub fn kernel_main(boot_info: &'static BootInfo) -> ! {
    println!("Hotwire Loading...");

    hotwire_os::init();

    let physical_memory_offset = VirtAddr::new(boot_info.physical_memory_offset);
    let mut mapper = unsafe { memory::init(physical_memory_offset) };
    let mut frame_allocator = unsafe { BootInfoFrameAllocator::init(&boot_info.memory_map) };
    allocator::init_heap(&mut mapper, &mut frame_allocator).expect("heap initialization failed");

    println!("Hotwire Initialized");
    println!();
    println!("version = {}", KERNEL_VERSION);
    println!("Built with Rust");

    #[cfg(test)]
    test_main();

    let mut executor = Executor::new();
    executor.spawn(Task::new(example_task()));
    executor.spawn(Task::new(keyboard::print_keypresses()));
    executor.run();

    println!("Kernel did not crash!");
    hotwire_os::hlt_loop();
}

async fn async_number() -> u32 {
    42
}

async fn example_task() {
    let number = async_number().await;
    println!("async number: {}", number);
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