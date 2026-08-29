# Task List: raw-ndk-sys Demo Scenarios

> 依据计划：[`plan.md`](./plan.md)
> 状态：待人工评审（Phase 3: Tasks）

---

## Phase A: 基础设施

- [ ] **Task 1: Rust JNI crate 骨架**
  - Description: 在 `demo/rust/` 创建 Cargo.toml（cdylib, edition 2024, jni=0.21, raw-ndk-sys path 依赖）和 src/lib.rs（JNI_OnLoad 空实现 + scenarios/mod.rs 模块声明 + panic hook 安装）
  - Acceptance: [ ] `cargo check` 通过（无 NDK 依赖即可编译） [ ] `lib.rs` 包含 `catch_unwind` panic hook
  - Verify: `cd demo/rust && cargo check`
  - Files: `demo/rust/Cargo.toml`, `demo/rust/src/lib.rs`, `demo/rust/src/scenarios/mod.rs`
  - Scope: S (3 files) | Dependencies: None

- [ ] **Task 2: Gradle cargo-ndk 集成**
  - Description: 在 `app/build.gradle.kts` 追加 `cargoBuildNdk` Exec task（调用 `cargo ndk -t arm64-v8a build --release`，工作目录 `../rust`）和 `copyNdkLib` task（将产物复制到 `src/main/jniLibs/arm64-v8a/`），将 `cargoBuildNdk` 挂到 `preBuild` 依赖链。`.gitignore` 追加 `jniLibs` 排除规则。
  - Acceptance: [ ] `./gradlew cargoBuildNdk` 成功产出 `.so` [ ] `./gradlew assembleDebug` APK 内含 `lib/arm64-v8a/libraw_ndk_demo.so`
  - Verify: `./gradlew cargoBuildNdk && ls app/src/main/jniLibs/arm64-v8a/`
  - Files: `demo/app/build.gradle.kts`, `demo/app/src/main/.gitignore`
  - Scope: S (2 files) | Dependencies: Task 1

- [ ] **Task 3: Kotlin 数据模型 + Compose Navigation 骨架**
  - Description: 创建 `model/Scenario.kt`（10 个场景的静态列表）、`bridge/NativeBridge.kt`（System.loadLibrary + 10 个 external fun 声明占位）、改写 `MainActivity.kt` 为 NavHost 列表页 + `ScenarioDetailScreen.kt` 详情页骨架
  - Acceptance: [ ] `./gradlew assembleDebug` 编译通过（Rust 未实现时 external fun 仅声明不调用不影响编译） [ ] 列表页显示 10 个场景卡片
  - Verify: `./gradlew assembleDebug`
  - Files: `demo/app/src/main/java/com/raw/ndk/demo/model/Scenario.kt`, `demo/app/src/main/java/com/raw/ndk/demo/bridge/NativeBridge.kt`, `demo/app/src/main/java/com/raw/ndk/demo/MainActivity.kt`, `demo/app/src/main/java/com/raw/ndk/demo/ScenarioDetailScreen.kt`
  - Scope: M (4 files) | Dependencies: None

### Checkpoint A: 空管线编译通过
- [ ] `cargo check` (Rust) + `./gradlew assembleDebug` (Android) 全部成功
- [ ] 人工评审后再进入 Phase B

---

## Phase B: 最小验证

- [ ] **Task 4: SC01 Android Log — 端到端打通**
  - Description: 实现 `scenarios/sc01_log.rs`（调用 `__android_log_write` 输出 INFO 级日志），在 `lib.rs` 注册 JNI 函数 `sc01Log(tag, msg) -> i32`，在 `NativeBridge.kt` 实现 `external fun sc01Log(tag: String, msg: String): Int`，在 `ScenarioDetailScreen` 中为 sc01 添加输入框 + 执行按钮 + 结果回显
  - Acceptance: [ ] `cargo ndk -t arm64-v8a build --release` 成功 [ ] APK 安装后点击执行返回 1 [ ] logcat 可见 `[raw-ndk-demo] Hello from Rust NDK!`
  - Verify: 真机安装执行 + `adb logcat | grep raw-ndk-demo`
  - Files: `demo/rust/src/scenarios/sc01_log.rs`, `demo/rust/src/scenarios/mod.rs`, `demo/rust/src/lib.rs`, `demo/app/src/main/java/com/raw/ndk/demo/bridge/NativeBridge.kt`, `demo/app/src/main/java/com/raw/ndk/demo/ScenarioDetailScreen.kt`
  - Scope: M (5 files) | Dependencies: Checkpoint A

### Checkpoint B: SC01 端到端跑通
- [ ] Kotlin → JNI → Rust → __android_log_write → 返回值 → UI 回显 全链路验证
- [ ] 人工评审后再进入 Phase C

---

## Phase C: 全场景实现

- [ ] **Task 5: SC02 Android Bitmap**
  - Description: `sc02_bitmap.rs` 调用 `AndroidBitmap_getInfo` + `AndroidBitmap_lockPixels` + `AndroidBitmap_unlockPixels`，JNI 函数接收 `JBitmap` 返回 JSON（width/height/format/stride）；UI 传入资源图片 Bitmap
  - Acceptance: [ ] 返回的 width/height 与 Kotlin `bitmap.width` 一致 [ ] 无 `UnsatisfiedLinkError`
  - Verify: 真机执行，UI 显示 bitmap 信息
  - Files: `demo/rust/src/scenarios/sc02_bitmap.rs`, `demo/app/.../NativeBridge.kt`, `demo/app/.../ScenarioDetailScreen.kt`
  - Scope: S (3 files) | Dependencies: Checkpoint B

- [ ] **Task 6: SC03 Asset Manager**
  - Description: `sc03_asset.rs` 调用 `AAssetManager_open` + `AAsset_read` + `AAsset_close`，JNI 接收 `JObject`（AssetManager）+ 文件名，返回文件内容字符串；需在 `app/src/main/assets/test.txt` 预置测试文件
  - Acceptance: [ ] 返回 `test.txt` 的完整内容
  - Verify: 真机执行，UI 显示文件内容
  - Files: `demo/rust/src/scenarios/sc03_asset.rs`, `demo/app/src/main/assets/test.txt`, `demo/app/.../NativeBridge.kt`, `demo/app/.../ScenarioDetailScreen.kt`
  - Scope: S (4 files) | Dependencies: Checkpoint B

- [ ] **Task 7: SC04 Sensor**
  - Description: `sc04_sensor.rs` 调用 `ASensorManager_getInstanceForPackage` + `ASensorManager_getDefaultSensor` + `ASensorEventQueue_getEvents`，返回加速度计 x,y,z；JNI 无参数，Rust 内部获取 ASensorManager
  - Acceptance: [ ] 返回非空字符串 "x.x,y.y,z.z"
  - Verify: 真机执行，UI 显示加速度值
  - Files: `demo/rust/src/scenarios/sc04_sensor.rs`, `demo/app/.../NativeBridge.kt`, `demo/app/.../ScenarioDetailScreen.kt`
  - Scope: S (3 files) | Dependencies: Checkpoint B

- [ ] **Task 8: SC05 Looper**
  - Description: `sc05_looper.rs` 调用 `ALooper_prepare(0)` + `ALooper_pollOnce(0, ...)` 非阻塞探测，返回 "Looper prepared: <ptr>" 或超时提示
  - Acceptance: [ ] 返回非空状态字符串
  - Verify: 真机执行
  - Files: `demo/rust/src/scenarios/sc05_looper.rs`, `demo/app/.../NativeBridge.kt`, `demo/app/.../ScenarioDetailScreen.kt`
  - Scope: S (3 files) | Dependencies: Checkpoint B

- [ ] **Task 9: SC06 Choreographer**
  - Description: `sc06_choreographer.rs` 调用 `AChoreographer_getInstance` + `AChoreographer_postFrameCallback`，回调中记录 frame time；由于回调异步，使用全局原子变量 + 轮询等待一帧后返回时间戳
  - Acceptance: [ ] 返回非零 frame time (nanoseconds)
  - Verify: 真机执行
  - Files: `demo/rust/src/scenarios/sc06_choreographer.rs`, `demo/app/.../NativeBridge.kt`, `demo/app/.../ScenarioDetailScreen.kt`
  - Scope: S (3 files) | Dependencies: Checkpoint B

- [ ] **Task 10: SC07 Trace**
  - Description: `sc07_trace.rs` 调用 `ATrace_beginSection("raw-ndk-demo")` + sleep 10ms + `ATrace_endSection()`，返回 "Trace section done: 10ms"
  - Acceptance: [ ] 返回非空字符串 [ ] systrace 可见 section
  - Verify: 真机执行
  - Files: `demo/rust/src/scenarios/sc07_trace.rs`, `demo/app/.../NativeBridge.kt`, `demo/app/.../ScenarioDetailScreen.kt`
  - Scope: S (3 files) | Dependencies: Checkpoint B

- [ ] **Task 11: SC08 Hardware Buffer**
  - Description: `sc08_hwbuffer.rs` 调用 `AHardwareBuffer_allocate`（1x1 RGBA8888）+ `AHardwareBuffer_describe` + `AHardwareBuffer_lock` + `AHardwareBuffer_unlock` + `AHardwareBuffer_free`，返回描述 JSON
  - Acceptance: [ ] 返回 "width=1 height=1 format=..." 且无 crash
  - Verify: 真机执行
  - Files: `demo/rust/src/scenarios/sc08_hwbuffer.rs`, `demo/app/.../NativeBridge.kt`, `demo/app/.../ScenarioDetailScreen.kt`
  - Scope: S (3 files) | Dependencies: Checkpoint B

- [ ] **Task 12: SC09 Image Decoder**
  - Description: `sc09_imagedecoder.rs` 调用 `AImageDecoder_createFromBuffer` + `AImageDecoder_getHeaderInfo` + `AImageDecoder_getMimeType`，返回 width/height/mime；需在 `assets/` 预置一张小 PNG
  - Acceptance: [ ] 返回 "Decoded: width=W height=H mime=image/png"
  - Verify: 真机执行
  - Files: `demo/rust/src/scenarios/sc09_imagedecoder.rs`, `demo/app/src/main/assets/test.png`, `demo/app/.../NativeBridge.kt`, `demo/app/.../ScenarioDetailScreen.kt`
  - Scope: S (4 files) | Dependencies: Checkpoint B

- [ ] **Task 13: SC10 Permission Manager**
  - Description: `sc10_permission.rs` 调用 `APermissionManager_checkPermission`，JNI 接收 permission string + pid + uid，返回 "GRANTED" / "DENIED" / "ERROR"
  - Acceptance: [ ] 对 CAMERA 权限返回 GRANTED 或 DENIED（取决于运行时状态）
  - Verify: 真机执行
  - Files: `demo/rust/src/scenarios/sc10_permission.rs`, `demo/app/.../NativeBridge.kt`, `demo/app/.../ScenarioDetailScreen.kt`
  - Scope: S (3 files) | Dependencies: Checkpoint B

### Checkpoint C: 全场景编译通过
- [ ] `cargo ndk -t arm64-v8a build --release` 成功
- [ ] `./gradlew assembleDebug` 成功
- [ ] 人工评审后再进入 Phase D

---

## Phase D: 集成验收

- [ ] **Task 14: Manifest 权限声明 + 资产文件**
  - Description: AndroidManifest.xml 追加 `<uses-permission android:name="android.permission.CAMERA" />`（SC10 需要）；确认 `assets/test.txt` 和 `assets/test.png` 存在
  - Acceptance: [ ] Manifest 含 CAMERA 声明 [ ] assets 目录含两个文件
  - Verify: 人工审阅
  - Files: `demo/app/src/main/AndroidManifest.xml`
  - Scope: XS (1 file) | Dependencies: Checkpoint C

- [ ] **Task 15: 全量构建验证**
  - Description: 执行完整构建链 `cargo ndk build --release` → `./gradlew assembleDebug` → `./gradlew installDebug`，确认 APK 包含 `.so` 且安装成功
  - Acceptance: [ ] 全链零错误 [ ] APK 含 `lib/arm64-v8a/libraw_ndk_demo.so`
  - Verify: `./gradlew assembleDebug && unzip -l app/build/outputs/apk/debug/app-debug.apk | grep libraw_ndk_demo`
  - Files: 无（只读验证）
  - Scope: XS | Dependencies: Task 14

### Checkpoint D: 交付终审
- [ ] Spec Success Criteria 1~8 全部达成
- [ ] `git status` 确认无 `.so` / `bindings.rs` 产物入库
- [ ] 交付人工终审
