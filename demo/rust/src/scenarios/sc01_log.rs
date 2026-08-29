//! SC01: Android Log — call __android_log_write

use jni::sys::{JNIEnv, jclass, jstring, jint};
use raw_ndk_sys::*;
use std::ffi::CString;

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_raw_ndk_demo_bridge_NativeBridge_sc01Log(
    env: *mut JNIEnv,
    _class: jclass,
    tag: jstring,
    msg: jstring,
) -> jint {
    let tag_str = unsafe { crate::jstring_to_string(env, tag) };
    let msg_str = unsafe { crate::jstring_to_string(env, msg) };
    let tag_c = CString::new(tag_str).unwrap_or_default();
    let msg_c = CString::new(msg_str).unwrap_or_default();
    unsafe {
        __android_log_write(
            android_LogPriority_ANDROID_LOG_INFO as i32,
            tag_c.as_ptr(),
            msg_c.as_ptr(),
        )
    }
}
