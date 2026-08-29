//! SC09: Image Decoder — AImageDecoder_createFromBuffer / getHeaderInfo / getMimeType

use jni::sys::{JNIEnv, jclass, jbyteArray, jstring, jarray};
use raw_ndk_sys::*;

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_raw_ndk_demo_bridge_NativeBridge_sc09DecodeImage(
    env: *mut JNIEnv,
    _class: jclass,
    data: jbyteArray,
) -> jstring {
    let vtable = unsafe { &(*(*env)).v1_1 };
    let len = unsafe { (vtable.GetArrayLength)(env, data as jarray) };
    let ptr = unsafe { (vtable.GetByteArrayElements)(env, data, std::ptr::null_mut()) };
    if ptr.is_null() || len == 0 {
        return unsafe { crate::string_to_jstring(env, "Error: empty byte array") };
    }

    let mut decoder: *mut AImageDecoder = std::ptr::null_mut();
    let result = unsafe { AImageDecoder_createFromBuffer(ptr as *const std::ffi::c_void, len as usize, &mut decoder) };
    if result != 0 || decoder.is_null() {
        unsafe { (vtable.ReleaseByteArrayElements)(env, data, ptr, 1) };
        let msg = format!("Error: AImageDecoder_createFromBuffer failed (code={})", result);
        return unsafe { crate::string_to_jstring(env, &msg) };
    }

    let info_ptr = unsafe { AImageDecoder_getHeaderInfo(decoder) };
    let mime_ptr = if !info_ptr.is_null() {
        unsafe { AImageDecoderHeaderInfo_getMimeType(info_ptr) }
    } else {
        std::ptr::null()
    };

    let mime_str = if mime_ptr.is_null() {
        "unknown".to_string()
    } else {
        unsafe { std::ffi::CStr::from_ptr(mime_ptr) }.to_string_lossy().into_owned()
    };

    let (width, height) = if !info_ptr.is_null() {
        let w = unsafe { AImageDecoderHeaderInfo_getWidth(info_ptr) } as u32;
        let h = unsafe { AImageDecoderHeaderInfo_getHeight(info_ptr) } as u32;
        (w, h)
    } else {
        (0, 0)
    };

    let msg = format!("Decoded: width={} height={} mime={}", width, height, mime_str);

    unsafe { AImageDecoder_delete(decoder) };
    unsafe { (vtable.ReleaseByteArrayElements)(env, data, ptr, 1) };

    unsafe { crate::string_to_jstring(env, &msg) }
}
