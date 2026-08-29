# Implementation Plan: raw-ndk-sys Demo Scenarios

> 依据规格：[`../docs/SPEC-demo-scenarios.md`](../docs/SPEC-demo-scenarios.md)
> 能力地图：[`../docs/capability-map.md`](../docs/capability-map.md)
> 状态：待人工评审（Phase 2: Plan）

---

## Overview

在现有 `demo/` Android 项目中新增 Rust JNI 桥接 crate 和 10 个 Compose 场景页面，通过 cargo-ndk 自动交叉编译将 `.so` 打包进 APK。整体分 4 个 Phase 递进：基础设施 → 最小验证(sc01) → 全场景实现(sc02~sc10) → 集成验收。

## Architecture Decisions

- **A1: Rust crate 位置** — 放在 `demo/rust/`，与 `raw-ndk-sys/` 同级，path 依赖 `../../raw-ndk-sys`
- **A2: cdylib 名称** — `libraw_ndk_demo.so`，Kotlin 侧 `System.loadLibrary("raw_ndk_demo")`
- **A3: JNI 函数命名** — `Java_com_raw_ndk_demo_bridge_NativeBridge_scXX<Method>`，与 Kotlin `NativeBridge` object 的 `external fun` 一一对应
- **A4: Gradle 集成** — 在 `app/build.gradle.kts` 中追加 `task cargoBuildNdk(type: Exec)`，编译前自动调用 `cargo ndk`，产物复制到 `src/main/jniLibs/arm64-v8a/`
- **A5: Compose Navigation** — 单 Activity + Compose Navigation（`NavHost`），列表路由 `scenarios` + 详情路由 `scenario/{id}`，不引入 Fragment
- **A6: 线程安全** — 所有 NDK 调用通过 Kotlin `withContext(Dispatchers.IO)` 切到后台线程，UI 线程仅更新 State
- **A7: 错误处理** — Rust 侧捕获所有 `panic`（`std::panic::catch_unwind`），返回错误字符串；Kotlin 侧展示原始返回值
- **A8: jni crate 版本** — 使用 `jni = "0.21"`（当前稳定版），API 兼容 `JNIEnv` / `JClass` / `JString` 模式

## Implementation Order

```
Phase A: 基础设施 ──────────────────────────────────────
  Task 1 (Rust crate 骨架)  ──┐
  Task 2 (Gradle cargo-ndk)  ─┤── 并行
  Task 3 (Kotlin 数据模型+Nav) ┘
         │ Checkpoint A: 空管线编译通过
         ▼
Phase B: 最小验证 ──────────────────────────────────────
  Task 4 (SC01 Log: Rust+Kotlin+UI)
         │ Checkpoint B: sc01 端到端跑通
         ▼
Phase C: 全场景实现 ────────────────────────────────────
  Task 5  (SC02 Bitmap)      ──┐
  Task 6  (SC03 Asset)       ──┤
  Task 7  (SC04 Sensor)      ──┤
  Task 8  (SC05 Looper)      ──┤── 并行（Checkpoint B 后各自独立）
  Task 9  (SC06 Choreographer) ┤
  Task 10 (SC07 Trace)       ──┤
  Task 11 (SC08 HwBuffer)    ──┤
  Task 12 (SC09 ImageDecoder) ┤
  Task 13 (SC10 Permission)  ──┘
         │ Checkpoint C: 全场景编译通过
         ▼
Phase D: 集成验收 ──────────────────────────────────────
  Task 14 (资产文件 + Manifest 权限)
  Task 15 (全量构建验证)
         │ Checkpoint D: 交付终审
```

## Risks and Mitigations

| Risk | Impact | Mitigation |
|------|--------|------------|
| cargo-ndk 未安装 | High | Task 2 前检查 `cargo ndk --version`，未安装则提示 `cargo install cargo-ndk` |
| jni crate 0.21 API 与 NDK r27 头文件类型不匹配 | Med | Rust 侧仅用 jni crate 处理 JNI 交互；NDK 调用直接用 raw-ndk-ssys 原始指针，两套类型互不干扰 |
| Sensor/HwBuffer 场景在模拟器上无数据 | Low | Spec 已声明真机优先，模拟器返回 "N/A" 字符串 |
| Compose Navigation 版本与 Compose BOM 2026.02 不兼容 | Low | Task 3 中先验证 `navigation-compose` 依赖解析 |
| `.cargo/config.toml` linker 路径是 Windows host | Low | cargo-ndk 自带 linker 适配，不依赖 `.cargo/config.toml` |
| panic 跨 FFI 边界导致 app 崩溃 | High | A7: 全局 `catch_unwind` 包装 |

## Parallelization Opportunities

- **Phase A**: Task 1 / Task 2 / Task 3 互不依赖，可并行
- **Phase C**: Task 5~13 各自独立（仅依赖 Checkpoint B），可全部并行
- **Phase D**: Task 14 可与 Phase C 后半段并行
