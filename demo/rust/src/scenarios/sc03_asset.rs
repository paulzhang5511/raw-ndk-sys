//! SC03: Asset Manager — AAssetManager_open / read / close

use jni::sys::{JNIEnv, jclass, jobject, jstring};
use raw_ndk_sys::*;
use std::ffi::CString;

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_raw_ndk_demo_bridge_NativeBridge_sc03ReadAsset(
    env: *mut JNIEnv,
    _class: jclass,
    asset_manager: jobject,
    filename: jstring,
) -> jstring {
    let filename_str = unsafe { crate::jstring_to_string(env, filename) };

    let env_ptr = crate::cast_env(env);
    let native_am = unsafe { AAssetManager_fromJava(env_ptr, asset_manager as *mut std::ffi::c_void) };
    if native_am.is_null() {
        return unsafe { crate::string_to_jstring(env, "Error: AAssetManager_fromJava returned null") };
    }

    let c_filename = CString::new(filename_str.clone()).unwrap_or_default();
    let asset = unsafe { AAssetManager_open(native_am, c_filename.as_ptr(), AASSET_MODE_BUFFER as i32) };
    if asset.is_null() {
        let msg = format!("Error: AAssetManager_open failed for '{}'", filename_str);
        return unsafe { crate::string_to_jstring(env, &msg) };
    }

    let length = unsafe { AAsset_getLength(asset) };
    let mut buffer = vec![0u8; length as usize];
    let read = unsafe { AAsset_read(asset, buffer.as_mut_ptr() as *mut std::ffi::c_void, length as usize) };
    unsafe { AAsset_close(asset) };

    if read < 0 {
        return unsafe { crate::string_to_jstring(env, "Error: AAsset_read failed") };
    }

    let content = String::from_utf8_lossy(&buffer).into_owned();
    unsafe { crate::string_to_jstring(env, &content) }
}
