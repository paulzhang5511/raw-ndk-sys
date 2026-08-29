//! SC07: Trace — ATrace_beginSection / ATrace_endSection

use jni::sys::{JNIEnv, jclass, jstring};
use raw_ndk_sys::*;
use std::ffi::CString;

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_raw_ndk_demo_bridge_NativeBridge_sc07TraceSection(
    env: *mut JNIEnv,
    _class: jclass,
) -> jstring {
    let section_name = CString::new("raw-ndk-demo-sc07").unwrap_or_default();

    let start = std::time::Instant::now();

    unsafe {
        ATrace_beginSection(section_name.as_ptr());
    }

    std::thread::sleep(std::time::Duration::from_millis(10));

    unsafe {
        ATrace_endSection();
    }

    let elapsed = start.elapsed().as_millis();
    let msg = format!("Trace section done: {}ms (section: raw-ndk-demo-sc07)", elapsed);
    unsafe { crate::string_to_jstring(env, &msg) }
}
