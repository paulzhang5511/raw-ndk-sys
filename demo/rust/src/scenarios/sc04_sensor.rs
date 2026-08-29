//! SC04: Sensor — read accelerometer via ASensorEventQueue

use jni::sys::{JNIEnv, jclass, jstring};
use raw_ndk_sys::*;
use std::ffi::CString;

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_raw_ndk_demo_bridge_NativeBridge_sc04ReadAccelerometer(
    env: *mut JNIEnv,
    _class: jclass,
) -> jstring {
    let pkg = CString::new("").unwrap_or_default();
    let manager = unsafe { ASensorManager_getInstanceForPackage(pkg.as_ptr()) };
    if manager.is_null() {
        return unsafe { crate::string_to_jstring(env, "Error: ASensorManager_getInstanceForPackage returned null") };
    }

    let accel = unsafe { ASensorManager_getDefaultSensor(manager, ASENSOR_TYPE_ACCELEROMETER as i32) };
    if accel.is_null() {
        return unsafe { crate::string_to_jstring(env, "Error: No default accelerometer sensor") };
    }

    let looper = unsafe { ALooper_prepare(ALOOPER_PREPARE_ALLOW_NON_CALLBACKS as i32) };
    if looper.is_null() {
        return unsafe { crate::string_to_jstring(env, "Error: ALooper_prepare failed") };
    }

    let ident = 99i32;
    let event_queue = unsafe {
        ASensorManager_createEventQueue(manager, looper, ident, None, std::ptr::null_mut())
    };
    if event_queue.is_null() {
        return unsafe { crate::string_to_jstring(env, "Error: ASensorManager_createEventQueue failed") };
    }

    unsafe { ASensorEventQueue_enableSensor(event_queue, accel) };

    let mut event: ASensorEvent = unsafe { std::mem::zeroed() };
    let mut result_str = String::from("No sensor data");
    for _ in 0..10 {
        unsafe { ASensorEventQueue_setEventRate(event_queue, accel, 100000) };
        std::thread::sleep(std::time::Duration::from_millis(50));
        let count = unsafe { ASensorEventQueue_getEvents(event_queue, &mut event, 1) };
        if count > 0 {
            let v = unsafe { event.__bindgen_anon_1.__bindgen_anon_1.acceleration.__bindgen_anon_1.v };
            result_str = format!("accelerometer: x={}, y={}, z={}", v[0], v[1], v[2]);
            break;
        }
    }

    unsafe {
        ASensorEventQueue_disableSensor(event_queue, accel);
        ASensorManager_destroyEventQueue(manager, event_queue);
    }

    unsafe { crate::string_to_jstring(env, &result_str) }
}
