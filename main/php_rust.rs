#![no_std]

use core::panic::PanicInfo;

#[path = "../ext/standard/quot_print.rs"]
mod quot_print;
#[path = "../Zend/zend_string.rs"]
pub mod zend_string;

unsafe extern "C" {
    fn abort() -> !;
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    unsafe { abort() }
}

// Required by core even when all panics abort.
#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
