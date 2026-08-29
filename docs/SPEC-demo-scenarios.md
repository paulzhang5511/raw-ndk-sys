# Spec: raw-ndk-sys Demo Scenarios

> 来源：[`capability-map.md`](./capability-map.md)
> 状态：待人工评审（Phase 1: Specify）

---

## Objective

为 `raw-ndk-sys`（Android NDK r27c 的 Rust FFI 绑定 sys-crate）构建一套完整的端到端验证 Demo。通过 10 个真实 NDK 功能场景，验证从 Kotlin/Compose UI → JNI → Rust → NDK C API 全链路的正确性。

**目标用户**：raw-ndk-sys 的维护者和使用者，需要在真实 Android 设备上验证 FFI 绑定的可用性。

**成功标准**：10 个场景全部编译通过，APK 安装后每个场景在真机上执行并返回预期结果。

---

## ASSUMPTIONS

1. 本机已安装 `cargo-ndk`（`cargo install cargo-ndk`），且已添加 `aarch64-linux-android` target
2. `ANDROID_NDK_HOME` 环境变量已正确指向 NDK `27.3.13750724` 安装目录
3. 测试在真机（Android 10+ / API 29+）上运行，模拟器可用但部分硬件场景（sensor 等）可能无数据
4. demo 项目现有 AGP 9.3.2 + Kotlin 2.2.10 + Compose BOM 2026.02 保持不变
5. Rust toolchain 为 stable 通道，edition 2024
6. `raw-ndk-sys` crate 已能本地构建（`cargo build` 通过，`bindings.rs` 正常生成）
7. demo 的 `minSdk = 29` 与 raw-ndk-sys 的 API Level 29 对齐

---

## Tech Stack

| 项 | 选型 | 版本 |
|---|---|---|
| Android | AGP + Kotlin + Jetpack Compose | AGP 9.3.2 / Kotlin 2.2.10 / Compose BOM 2026.02 |
| Rust | cargo-ndk + jni crate | cargo-ndk latest / jni = "0.21" |
| NDK | Android NDK r27c | 27.3.13750724 |
| ABI | aarch64-linux-android (主) | API Level 29 |
| UI | Compose Navigation (列表→详情) | Material 3 |

---

## Commands

```bash
# ── Rust 侧 ──
# 安装 cargo-ndk（仅需一次）
cargo install cargo-ndk
rustup target add aarch64-linux-android

# 构建 Rust cdylib（需 ANDROID_NDK_HOME 已设置）
export ANDROID_NDK_HOME=/path/to/ndk/27.3.13750724
cd demo/rust
cargo ndk -t arm64-v8a build --release

# Rust 单元测试（宿主侧，不需要设备）
cargo test -- --nocapture

# ── Android 侧 ──
# 构建 APK（会自动触发 Rust 编译 task）
cd demo
./gradlew assembleDebug

# 安装到设备
./gradlew installDebug

# ── 全量验证 ──
# 1. Rust 侧编译 + 测试
cd demo/rust && cargo test -- --nocapture && cd ..
# 2. Android 侧编译
./gradlew assembleDebug
# 3. 安装并在设备上逐个执行 10 个场景
./gradlew installDebug
```

---

## Project Structure

```
RawSdkSys/
├── raw-ndk-sys/                 # 已有 sys-crate（不修改）
├── docs/
│   ├── capability-map.md        # Phase 0 能力地图
│   └── SPEC-demo-scenarios.md   # 本规格文档
└── demo/                        # Android Demo 项目
    ├── settings.gradle.kts
    ├── build.gradle.kts
    ├── gradle/
    ├── app/
    │   ├── build.gradle.kts     # 追加 cargo-ndk build task + jniLibs sourceSet
    │   └── src/main/
    │       ├── AndroidManifest.xml
    │       ├── jniLibs/arm64-v8a/libraw_ndk_demo.so  # Rust 构建产物（gitignore）
    │       ├── res/              # 已有资源
    │       └── java/com/raw/ndk/demo/
    │           ├── MainActivity.kt        # 列表页
    │           ├── ScenarioDetailActivity.kt  # 详情页
    │           ├── bridge/NativeBridge.kt # JNI external 声明
    │           ├── model/Scenario.kt      # 场景数据模型
    │           └── ui/theme/              # 已有主题
    └── rust/                     # Rust JNI 桥接 crate（新增）
        ├── Cargo.toml
        └── src/
            ├── lib.rs            # JNI_OnLoad + 模块声明
            └── scenarios/
                ├── mod.rs
                ├── sc01_log.rs
                ├── sc02_bitmap.rs
                ├── sc03_asset.rs
                ├── sc04_sensor.rs
                ├── sc05_looper.rs
                ├── sc06_choreographer.rs
                ├── sc07_trace.rs
                ├── sc08_hwbuffer.rs
                ├── sc09_imagedecoder.rs
                └── sc10_permission.rs
```

---

## Code Style

### Rust (JNI Bridge)

```rust
// demo/rust/src/scenarios/sc01_log.rs

use jni::JNIEnv;
use jni::objects::{JClass, JString};
use raw_ndk_sys::*;

/// SC01: 调用 __android_log_write 输出日志
#[no_mangle]
pub extern "system" fn Java_com_raw_ndk_demo_bridge_NativeBridge_sc01Log(
    _env: JNIEnv,
    _class: JClass,
    tag: JString,
    msg: JString,
) -> i32 {
    let tag_ptr = _env.get_string(&tag).unwrap().as_ptr();
    let msg_ptr = _env.get_string(&msg).unwrap().as_ptr();
    unsafe {
        __android_log_write(
            android_LogPriority_ANDROID_LOG_INFO as i32,
            tag_ptr as *const i8,
            msg_ptr as *const i8,
        )
    }
}
```

### Kotlin (Bridge + UI)

```kotlin
// demo/app/src/main/java/com/raw/ndk/demo/bridge/NativeBridge.kt
package com.raw.ndk.demo.bridge

object NativeBridge {
    init { System.loadLibrary("raw_ndk_demo") }

    external fun sc01Log(tag: String, msg: String): Int
    external fun sc02BitmapInfo(bitmap: android.graphics.Bitmap): String
    // ... 10 个场景
}
```

```kotlin
// 场景列表项
data class Scenario(
    val id: String,        // "sc01-log"
    val title: String,     // "Android Log"
    val description: String,
    val ndkApi: String,    // "__android_log_write"
)
```

---

## 10 个场景详细规格

### SC01: Android Log (`android/log.h` → `liblog.so`)

- **NDK API**: `__android_log_write(priority, tag, msg)`
- **UI 触发**: 输入 tag + message，点击 "Write Log"
- **验证**: 返回值 = 1（成功），logcat 可见输出
- **Kotlin 声明**: `external fun sc01Log(tag: String, msg: String): Int`

### SC02: Android Bitmap (`android/bitmap.h` → `libjnigraphics.so`)

- **NDK API**: `AndroidBitmap_getInfo()`, `AndroidBitmap_lockPixels()`, `AndroidBitmap_unlockPixels()`
- **UI 触发**: 从资源加载一张图片传给 Rust，返回 width/height/format/stride
- **验证**: 返回的 BitmapInfo 与 Kotlin 侧 `bitmap.width` / `bitmap.height` 一致
- **Kotlin 声明**: `external fun sc02BitmapInfo(bitmap: Bitmap): String`（返回 JSON）

### SC03: Asset Manager (`android/asset_manager.h` → `libandroid.so`)

- **NDK API**: `AAssetManager_open()`, `AAsset_read()`, `AAsset_close()`
- **UI 触发**: Kotlin 传递 `AssetManager`，Rust 读取 `test.txt` 资产文件
- **验证**: 返回文件内容字符串
- **Kotlin 声明**: `external fun sc03ReadAsset(assetManager: AssetManager, filename: String): String`

### SC04: Sensor (`android/sensor.h` → `libandroid.so`)

- **NDK API**: `ASensorManager_getInstanceForPackage()`, `ASensorManager_getDefaultSensor()`, `ASensorEventQueue_getEvents()`
- **UI 触发**: 读取加速度计（TYPE_ACCELEROMETER），返回最新一组 x/y/z 值
- **验证**: 返回非零值（设备平放时 z ≈ 9.8）
- **Kotlin 声明**: `external fun sc04ReadAccelerometer(): String`（返回 "x,y,z"）

### SC05: Looper (`android/looper.h` → `libandroid.so`)

- **NDK API**: `ALooper_prepare()`, `ALooper_create()`, `ALooper_pollOnce()`
- **UI 触发**: 创建 Looper，poll once with timeout=0（非阻塞），返回 Looper 创建状态
- **验证**: 返回 "Looper prepared" 或超时提示
- **Kotlin 声明**: `external fun sc05TestLooper(): String`

### SC06: Choreographer (`android/choreographer.h` → `libandroid.so`)

- **NDK API**: `AChoreographer_getInstance()`, `AChoreographer_postFrameCallback()`
- **UI 触发**: 注册帧回调，等待一帧后返回帧时间戳
- **验证**: 返回非零 frame time (nanoseconds)
- **Kotlin 声明**: `external fun sc06PostFrameCallback(): String`（返回时间戳）

### SC07: Trace (`android/trace.h` → `libandroid.so`)

- **NDK API**: `ATrace_beginSection()`, `ATrace_endSection()`
- **UI 触发**: 模拟一段 trace section（begin → sleep 10ms → end），返回耗时
- **验证**: 返回 "Trace section: <duration>ms"，systrace 可见
- **Kotlin 声明**: `external fun sc07TraceSection(): String`

### SC08: Hardware Buffer (`android/hardware_buffer.h` → `libandroid.so`)

- **NDK API**: `AHardwareBuffer_allocate()`, `AHardwareBuffer_describe()`, `AHardwareBuffer_lock()`, `AHardwareBuffer_unlock()`, `AHardwareBuffer_free()`
- **UI 触发**: 分配 1x1 RGBA8888 HardwareBuffer，返回描述信息，释放
- **验证**: 返回 "HardwareBuffer allocated: width=1 height=1 format=..."
- **Kotlin 声明**: `external fun sc08AllocateHwBuffer(): String`

### SC09: Image Decoder (`android/imagedecoder.h` → `libjnigraphics.so`)

- **NDK API**: `AImageDecoder_createFromBuffer()`, `AImageDecoder_getHeaderInfo()`, `AImageDecoder_decode()`
- **UI 触发**: 传入一个 PNG 图片字节数组，Rust 解码并返回 width/height/mime
- **验证**: 返回 "Decoded: width=W height=H mime=image/png"
- **Kotlin 声明**: `external fun sc09DecodeImage(data: ByteArray): String`

### SC10: Permission Manager (`android/permission_manager.h` → `libandroid.so`)

- **NDK API**: `APermissionManager_checkPermission()`
- **UI 触发**: 检查 CAMERA 权限，返回授权状态
- **验证**: 返回 "GRANTED" 或 "DENIED"
- **Kotlin 声明**: `external fun sc10CheckPermission(permission: String, pid: Int, uid: Int): String`

---

## Testing Strategy

- **Rust 单元测试** (`demo/rust/src/`): 验证 JNI 函数签名编译通过、类型引用正确。由于 NDK 符号仅在 Android 上可用，宿主侧 `cargo test` 仅做编译验证（不链接 NDK 库）。
- **Android Instrumented 测试** (`demo/app/src/androidTest/"): 针对每个场景编写 `@Test`，调用 NativeBridge 对应方法并断言返回值。
- **手动验证**: APK 安装后在真机上逐个场景执行，观察 UI 回显和 logcat 输出。
- **验收命令**: `cargo test` (Rust 编译) + `./gradlew assembleDebug` (APK 构建) + 手动真机执行。

---

## Boundaries

**Always（始终执行）：**
- Rust 侧所有 NDK 调用必须在 `unsafe { }` 块中，并在函数文档注释中标注调用的 C API
- Kotlin `external fun` 声明与 Rust `#[no_mangle] pub extern "system"` 函数名严格对应
- `System.loadLibrary()` 在 `NativeBridge` 的 `init` 块中调用一次
- 每个场景的 Rust 函数对 JNI 异常做基本处理（返回错误字符串而非 panic）

**Ask first（先询问）：**
- 修改 `raw-ndk-sys` 的 `wrapper.h` 或 `build.rs`
- 新增 Rust crate 依赖（除 `jni` 和 `raw-ndk-sys` 外）
- 变更 AndroidManifest 权限声明
- 修改 `minSdk` / `targetSdk` / `compileSdk`

**Never（禁止）：**
- 在 Rust 侧 panic 而不捕获（会导致 app 崩溃）
- 在 UI 线程执行耗时的 NDK 调用（通过 `withContext(Dispatchers.IO)` 切换）
- 修改 `raw-ndk-sys` crate 的任何文件
- 将 `.so` 产物或 `bindings.rs` 提交到版本库

---

## Success Criteria

1. `cargo ndk -t arm64-v8a build --release` 在 `demo/rust/` 下成功，产出 `libraw_ndk_demo.so`
2. `./gradlew assembleDebug` 在 `demo/` 下成功，APK 包含 `lib/arm64-v8a/libraw_ndk_demo.so`
3. APK 安装到 API 29+ 真机，10 个场景全部可执行
4. 每个场景的 UI 回显与预期一致（详见各场景规格的"验证"项）
5. logcat 中可观察到 SC01 的日志输出
6. Rust 侧 `cargo test` 编译通过零警告
7. Kotlin 侧无 `UnsatisfiedLinkError`
8. 不修改 `raw-ndk-sys/` 目录下任何文件

---

## Open Questions

1. **cargo-ndk 是否已安装？** 若未安装需先 `cargo install cargo-ndk`。
2. **测试设备 ABI？** 假设 arm64-v8a，若需 x86_64 模拟器支持需追加 target。
3. **SC09 图片资源**：需要一个内置的 PNG 文件放在 `assets/` 中，是否可使用任意小尺寸 PNG？
4. **SC03 资产文件**：需要在 `app/src/main/assets/` 创建 `test.txt`，内容自定。
