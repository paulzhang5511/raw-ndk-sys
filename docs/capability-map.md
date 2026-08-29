# Capability Map: raw-ndk-sys Demo Scenarios

> 状态：待人工评审（Phase 0）

## Objective

在现有 `demo/` Android 项目中，通过 Rust JNI 桥接层调用 `raw-ndk-sys` 提供的 NDK C FFI 绑定，编写 10 个功能场景的端到端验证代码。每个场景从 Kotlin/Compose UI 触发 → JNI 调用 → Rust 执行 NDK API → 返回结果到 UI 展示。

## Module Table

| Module id | 场景 | NDK 域 | 头文件 | 链接库 | Depends on |
|---|---|---|---|---|---|
| sc01-log | Android Log | android/log.h | liblog.so | — |
| sc02-bitmap | Android Bitmap | android/bitmap.h | libjnigraphics.so | — |
| sc03-asset | Asset Manager | android/asset_manager.h | libandroid.so | — |
| sc04-sensor | Sensor | android/sensor.h | libandroid.so | — |
| sc05-looper | Looper | android/looper.h | libandroid.so | — |
| sc06-choreographer | Choreographer | android/choreographer.h | libandroid.so | — |
| sc07-trace | Trace | android/trace.h | libandroid.so | — |
| sc08-hwbuffer | Hardware Buffer | android/hardware_buffer.h | libandroid.so | — |
| sc09-imagedecoder | Image Decoder | android/imagedecoder.h | libjnigraphics.so | — |
| sc10-permission | Permission Manager | android/permission_manager.h | libandroid.so | — |

## Build Order

```
sc01-log → sc02~sc10 (sc01 完成后，基础设施就绪，其余场景可并行)
```

**理由**：sc01-log 建立最小 JNI 通路（Kotlin→Rust→NDK Log→UI 回显），验证整个管线的正确性。其余 9 个场景在管线验证通过后独立开发，互不依赖。

## Architecture Overview

```
demo/                              Android 项目
├── app/                           Compose UI + Kotlin
│   └── src/main/java/.../
│       ├── MainActivity.kt        列表页 — 展示 10 个场景卡片
│       ├── ScenarioDetail.kt      详情页 — 触发测试 + 展示结果
│       ├── bridge/                JNI 声明 (external fun)
│       └── model/                 场景数据模型
├── rust/                          Rust JNI 桥接 crate (cdylib)
│   ├── Cargo.toml                 依赖 raw-ndk-sys (path) + jni crate
│   ├── src/
│   │   ├── lib.rs                 JNI_OnLoad + 模块注册
│   │   └── scenarios/
│   │       ├── sc01_log.rs
│   │       ├── sc02_bitmap.rs
│   │       └── ...                10 个场景模块
│   └── build.rs                   (可选) 预构建钩子
└── build.gradle.kts               cargo-ndk 集成 task
```

## Key Decisions

1. **集成方式**：cargo-ndk 自动交叉编译，Gradle task 调用，产物输出到 `app/src/main/jniLibs/<abi>/`
2. **JNI 桥接**：Rust `jni` crate，cdylib 输出，`#[no_mangle]` 导出 JNI 函数
3. **UI 形态**：列表（10 卡片） → 详情页（执行 + 结果）
4. **依赖路径**：`raw-ndk-sys = { path = "../../raw-ndk-sys" }`
