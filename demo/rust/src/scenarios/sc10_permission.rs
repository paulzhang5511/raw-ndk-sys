//! SC10: Permission Manager — APermissionManager_checkPermission

use jni::sys::{JNIEnv, jclass, jstring, jint};
use raw_ndk_sys::*;
use std::ffi::CString;

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_raw_ndk_demo_bridge_NativeBridge_sc10CheckPermission(
    env: *mut JNIEnv,
    _class: jclass,
    permission: jstring,
    pid: jint,
    uid: jint,
) -> jstring {
    let perm_str = unsafe { crate::jstring_to_string(env, permission) };
    let perm_c = CString::new(perm_str).unwrap_or_default();

    let mut granted: i32 = -1;
    let result = unsafe {
        APermissionManager_checkPermission(perm_c.as_ptr(), pid as pid_t, uid as uid_t, &mut granted)
    };

    let msg = if result != 0 {
        format!("Error: APermissionManager_checkPermission failed (code={})", result)
    } else {
        match granted {
            0 => "GRANTED".to_string(),
            -1 => "DENIED".to_string(),
            _ => format!("UNKNOWN (granted={})", granted),
        }
    };

    unsafe { crate::string_to_jstring(env, &msg) }
}
