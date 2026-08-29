package com.raw.ndk.demo.model

data class Scenario(
    val id: String,
    val title: String,
    val description: String,
    val ndkApi: String,
    val linkedLib: String,
)

val scenarios = listOf(
    Scenario("sc01-log", "Android Log", "Write a log entry via __android_log_write", "__android_log_write", "liblog.so"),
    Scenario("sc02-bitmap", "Android Bitmap", "Get Bitmap info via AndroidBitmap_getInfo", "AndroidBitmap_getInfo / lockPixels", "libjnigraphics.so"),
    Scenario("sc03-asset", "Asset Manager", "Read an asset file via AAssetManager_open", "AAssetManager_open / read", "libandroid.so"),
    Scenario("sc04-sensor", "Sensor", "Read accelerometer via ASensorEventQueue", "ASensorManager_getDefaultSensor", "libandroid.so"),
    Scenario("sc05-looper", "Looper", "Prepare and poll a Looper via ALooper_prepare", "ALooper_prepare / pollOnce", "libandroid.so"),
    Scenario("sc06-choreographer", "Choreographer", "Post a frame callback via AChoreographer", "AChoreographer_postFrameCallback", "libandroid.so"),
    Scenario("sc07-trace", "Trace", "Begin/end a trace section via ATrace", "ATrace_beginSection / endSection", "libandroid.so"),
    Scenario("sc08-hwbuffer", "Hardware Buffer", "Allocate and describe a HardwareBuffer", "AHardwareBuffer_allocate / describe", "libandroid.so"),
    Scenario("sc09-imagedecoder", "Image Decoder", "Decode a PNG via AImageDecoder", "AImageDecoder_createFromBuffer", "libjnigraphics.so"),
    Scenario("sc10-permission", "Permission Manager", "Check a permission via APermissionManager", "APermissionManager_checkPermission", "libandroid.so"),
)
