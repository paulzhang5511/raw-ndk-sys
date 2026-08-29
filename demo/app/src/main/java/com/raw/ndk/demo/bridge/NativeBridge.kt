package com.raw.ndk.demo.bridge

import android.graphics.Bitmap
import android.content.res.AssetManager
import android.os.Build

object NativeBridge {
    init { System.loadLibrary("raw_ndk_demo") }

    external fun sc01Log(tag: String, msg: String): Int
    external fun sc02BitmapInfo(bitmap: Bitmap): String
    external fun sc03ReadAsset(assetManager: AssetManager, filename: String): String
    external fun sc04ReadAccelerometer(): String
    external fun sc05TestLooper(): String
    external fun sc06PostFrameCallback(): String
    external fun sc07TraceSection(): String
    external fun sc08AllocateHwBuffer(): String
    external fun sc09DecodeImage(data: ByteArray): String
    external fun sc10CheckPermission(permission: String, pid: Int, uid: Int): String
}
