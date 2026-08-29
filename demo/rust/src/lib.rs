//! # raw-ndk-demo
//! Rust JNI bridge for testing raw-ndk-sys bindings.
//! All 10 scenarios are implemented in submodules under `scenarios/`.
//!
//! Native method signatures use raw `jni::sys` types (not the jni crate's
//! safe wrappers) so the ABI exactly matches what the JVM passes.

use jni::JavaVM;
use jni::sys::{JNIEnv, jstring};
use std::sync::OnceLock;

static JVM: OnceLock<JavaVM> = OnceLock::new();

/// Helper: convert a raw `jstring` to a Rust `String` via the JNI vtable.
pub unsafe fn jstring_to_string(env: *mut JNIEnv, jstr: jstring) -> String {
    if jstr.is_null() {
        return String::new();
    }
    unsafe {
        let vtable = &(*(*env)).v1_1;
        let chars = (vtable.GetStringUTFChars)(env, jstr, std::ptr::null_mut());
        if chars.is_null() {
            return String::new();
        }
        let s = std::ffi::CStr::from_ptr(chars).to_string_lossy().into_owned();
        (vtable.ReleaseStringUTFChars)(env, jstr, chars);
        s
    }
}

/// Helper: create a new `jstring` from a Rust `&str` via the JNI vtable.
pub unsafe fn string_to_jstring(env: *mut JNIEnv, s: &str) -> jstring {
    unsafe {
        let c = std::ffi::CString::new(s).unwrap_or_default();
        let vtable = &(*(*env)).v1_1;
        (vtable.NewStringUTF)(env, c.as_ptr())
    }
}

/// Cast `jni::sys::JNIEnv` (jni-sys's `*const JNINativeInterface_`) to
/// `raw_ndk_sys::JNIEnv` (bindgen's `*const JNINativeInterface`).
/// Both are `*const` pointers to layout-compatible C structs.
pub fn cast_env(env: *mut JNIEnv) -> *mut raw_ndk_sys::JNIEnv {
    env as *mut raw_ndk_sys::JNIEnv
}

mod scenarios;

#[unsafe(no_mangle)]
pub extern "system" fn JNI_OnLoad(vm: JavaVM) -> jni::sys::jint {
    let _ = JVM.set(vm);
    jni::sys::JNI_VERSION_1_6
}
