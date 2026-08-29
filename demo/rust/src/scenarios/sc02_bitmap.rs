//! SC02: Android Bitmap — AndroidBitmap_getInfo / lockPixels / unlockPixels

use jni::sys::{JNIEnv, jclass, jobject, jstring};
use raw_ndk_sys::*;

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_raw_ndk_demo_bridge_NativeBridge_sc02BitmapInfo(
    env: *mut JNIEnv,
    _class: jclass,
    bitmap: jobject,
) -> jstring {
    let mut info: AndroidBitmapInfo = unsafe { std::mem::zeroed() };

    let env_ptr = crate::cast_env(env);
    let result = unsafe { AndroidBitmap_getInfo(env_ptr, bitmap as *mut std::ffi::c_void, &mut info) };
    if result != 0 {
        let s = "Error: AndroidBitmap_getInfo failed";
        return unsafe { crate::string_to_jstring(env, s) };
    }

    let width = info.width;
    let height = info.height;
    let format = info.format;
    let stride = info.stride;

    let mut pixels: *mut std::ffi::c_void = std::ptr::null_mut();
    let lock_result = unsafe { AndroidBitmap_lockPixels(env_ptr, bitmap as *mut std::ffi::c_void, &mut pixels) };
    if lock_result != 0 {
        let s = "Error: AndroidBitmap_lockPixels failed";
        return unsafe { crate::string_to_jstring(env, s) };
    }
    unsafe { AndroidBitmap_unlockPixels(env_ptr, bitmap as *mut std::ffi::c_void) };

    let format_name = match format {
        0 => "NONE",
        1 => "RGBA_8888",
        3 => "RGB_565",
        4 => "RGBA_4444",
        5 => "A_8",
        6 => "RGBA_F16",
        8 => "RGBA_1010102",
        _ => "UNKNOWN",
    };

    let json = format!(
        r#"{{"width":{},"height":{},"format":"{}","stride":{}}}"#,
        width, height, format_name, stride
    );
    unsafe { crate::string_to_jstring(env, &json) }
}
