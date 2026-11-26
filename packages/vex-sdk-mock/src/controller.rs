//! V5 Controller

use core::ffi::c_char;

pub use vex_sdk::{V5_ControllerId, V5_ControllerIndex, V5_ControllerStatus};

#[unsafe(no_mangle)]
pub extern "C" fn vexControllerGet(id: V5_ControllerId, index: V5_ControllerIndex) -> i32 {
    Default::default()
}
#[unsafe(no_mangle)]
pub extern "C" fn vexControllerConnectionStatusGet(id: V5_ControllerId) -> V5_ControllerStatus {
    Default::default()
}
#[unsafe(no_mangle)]
pub extern "C" fn vexControllerTextSet(
    id: V5_ControllerId,
    line: u32,
    col: u32,
    buf: *const c_char,
) -> bool {
    Default::default()
}
