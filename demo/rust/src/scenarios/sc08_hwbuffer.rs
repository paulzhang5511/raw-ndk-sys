//! SC08: Hardware Buffer — AHardwareBuffer_allocate / describe / lock / unlock / release

use jni::sys::{JNIEnv, jclass, jstring};
use raw_ndk_sys::*;

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_raw_ndk_demo_bridge_NativeBridge_sc08AllocateHwBuffer(
    env: *mut JNIEnv,
    _class: jclass,
) -> jstring {
    let mut desc: AHardwareBuffer_Desc = unsafe { std::mem::zeroed() };
    desc.width = 1;
    desc.height = 1;
    desc.layers = 1;
    desc.format = AHardwareBuffer_Format_AHARDWAREBUFFER_FORMAT_R8G8B8A8_UNORM;
    desc.usage = AHardwareBuffer_UsageFlags_AHARDWAREBUFFER_USAGE_CPU_READ_OFTEN as u64;

    let mut buffer: *mut AHardwareBuffer = std::ptr::null_mut();
    let result = unsafe { AHardwareBuffer_allocate(&desc, &mut buffer) };
    if result != 0 || buffer.is_null() {
        let msg = format!("Error: AHardwareBuffer_allocate failed (code={})", result);
        return unsafe { crate::string_to_jstring(env, &msg) };
    }

    let mut actual_desc: AHardwareBuffer_Desc = unsafe { std::mem::zeroed() };
    unsafe { AHardwareBuffer_describe(buffer, &mut actual_desc) };

    let mut addr: *mut std::ffi::c_void = std::ptr::null_mut();
    let lock_result = unsafe {
        AHardwareBuffer_lock(
            buffer,
            AHardwareBuffer_UsageFlags_AHARDWAREBUFFER_USAGE_CPU_READ_OFTEN as u64,
            -1,
            std::ptr::null(),
            &mut addr,
        )
    };

    if lock_result == 0 {
        unsafe { AHardwareBuffer_unlock(buffer, std::ptr::null_mut()) };
    }

    let msg = format!(
        "HardwareBuffer allocated: width={} height={} format={} usage=0x{:x} lock={}",
        actual_desc.width, actual_desc.height, actual_desc.format, actual_desc.usage, lock_result
    );

    unsafe { AHardwareBuffer_release(buffer) };

    unsafe { crate::string_to_jstring(env, &msg) }
}
