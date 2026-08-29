//! SC05: Looper — ALooper_prepare / pollOnce

use jni::sys::{JNIEnv, jclass, jstring};
use raw_ndk_sys::*;

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_raw_ndk_demo_bridge_NativeBridge_sc05TestLooper(
    env: *mut JNIEnv,
    _class: jclass,
) -> jstring {
    let looper = unsafe { ALooper_prepare(ALOOPER_PREPARE_ALLOW_NON_CALLBACKS as i32) };
    if looper.is_null() {
        return unsafe { crate::string_to_jstring(env, "Error: ALooper_prepare failed") };
    }

    let mut fd: i32 = -1;
    let mut events: i32 = 0;
    let mut data: *mut std::ffi::c_void = std::ptr::null_mut();
    let poll_result = unsafe { ALooper_pollOnce(0, &mut fd, &mut events, &mut data) };

    let msg = format!("Looper prepared at {:p}, pollOnce returned: {} (timeout=0ms)", looper, poll_result);
    unsafe { crate::string_to_jstring(env, &msg) }
}
