//! SC06: Choreographer — AChoreographer_postFrameCallback64
//!
//! AChoreographer_getInstance must be called on a thread with a Looper.
//! We prepare a Looper, get the choreographer, post the callback, then
//! poll the Looper to let the callback fire.

use jni::sys::{JNIEnv, jclass, jstring};
use raw_ndk_sys::*;
use std::sync::atomic::{AtomicI64, Ordering};

static FRAME_TIME_NS: AtomicI64 = AtomicI64::new(0);

unsafe extern "C" fn frame_callback64(frame_time_nanos: i64, _data: *mut std::ffi::c_void) {
    FRAME_TIME_NS.store(frame_time_nanos, Ordering::SeqCst);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_raw_ndk_demo_bridge_NativeBridge_sc06PostFrameCallback(
    env: *mut JNIEnv,
    _class: jclass,
) -> jstring {
    FRAME_TIME_NS.store(0, Ordering::SeqCst);

    // Prepare a Looper on this thread (idempotent — returns existing if already prepared)
    let looper = unsafe { ALooper_prepare(0) };
    if looper.is_null() {
        return unsafe { crate::string_to_jstring(env, "Error: ALooper_prepare returned null") };
    }

    let choreographer = unsafe { AChoreographer_getInstance() };
    if choreographer.is_null() {
        return unsafe { crate::string_to_jstring(env, "Error: AChoreographer_getInstance returned null") };
    }

    unsafe {
        AChoreographer_postFrameCallback64(choreographer, Some(frame_callback64), std::ptr::null_mut());
    }

    // Poll the Looper to let the frame callback fire
    for _ in 0..120 {
        let ft = FRAME_TIME_NS.load(Ordering::SeqCst);
        if ft > 0 {
            let msg = format!("Frame callback fired, frame time: {} ns", ft);
            return unsafe { crate::string_to_jstring(env, &msg) };
        }
        // Poll with a short timeout to process the choreographer callback
        unsafe { ALooper_pollOnce(16, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()); }
    }

    unsafe { crate::string_to_jstring(env, "Timeout: frame callback did not fire within 2s") }
}
