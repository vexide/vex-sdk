//! V5 Smart Radio

use core::ffi::c_char;

use crate::V5_DeviceT;

unsafe extern "system" {
    pub fn vexDeviceGenericRadioConnection(
        device: V5_DeviceT,
        link_id: *mut c_char,
        r#type: bool,
        ov: bool,
    );
    pub fn vexDeviceGenericRadioWriteFree(device: V5_DeviceT) -> i32;
    pub fn vexDeviceGenericRadioTransmit(device: V5_DeviceT, data: *const u8, size: i32) -> i32;
    pub fn vexDeviceGenericRadioReceiveAvail(device: V5_DeviceT) -> i32;
    pub fn vexDeviceGenericRadioReceive(device: V5_DeviceT, data: *mut u8, size: i32) -> i32;
    pub fn vexDeviceGenericRadioLinkStatus(device: V5_DeviceT) -> bool;
}
