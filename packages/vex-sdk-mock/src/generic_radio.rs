//! V5 Smart Radio

use core::ffi::c_char;

use vex_sdk::V5_DeviceT;

#[unsafe(no_mangle)]
pub extern "C" fn vexDeviceGenericRadioConnection(
    device: V5_DeviceT,
    link_id: *mut c_char,
    r#type: bool,
    ov: bool,
) {
}
#[unsafe(no_mangle)]
pub extern "C" fn vexDeviceGenericRadioWriteFree(device: V5_DeviceT) -> i32 {
    Default::default()
}
#[unsafe(no_mangle)]
pub extern "C" fn vexDeviceGenericRadioTransmit(
    device: V5_DeviceT,
    data: *const u8,
    size: i32,
) -> i32 {
    Default::default()
}
#[unsafe(no_mangle)]
pub extern "C" fn vexDeviceGenericRadioReceiveAvail(device: V5_DeviceT) -> i32 {
    Default::default()
}
#[unsafe(no_mangle)]
pub extern "C" fn vexDeviceGenericRadioReceive(
    device: V5_DeviceT,
    data: *mut u8,
    size: i32,
) -> i32 {
    Default::default()
}
#[unsafe(no_mangle)]
pub extern "C" fn vexDeviceGenericRadioLinkStatus(device: V5_DeviceT) -> bool {
    Default::default()
}
