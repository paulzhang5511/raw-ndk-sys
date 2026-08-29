这里是 **`raw-ndk-sys`** 项目的完整、详细设计文档。您可以直接将其保存为项目根目录下的 `DESIGN.md` 或作为团队技术规范文档。

---

# `raw-ndk-sys` 架构与设计文档 (Design Document)

* **库名称**：`raw-ndk-sys`
* **目标 NDK 版本**：`27.3.13750724`
* **Rust Edition**：`2024`
* **绑定工具**：`bindgen 0.72.1`
* **设计定位**：为 Rust 生态提供轻量、透明、无额外抽象的 Android NDK 27 原始 C FFI 接口绑定（Sys-crate）。

---

## 1. 概述与设计目标 (Overview & Objectives)

### 1.1 背景与痛点

在跨平台开发、高性能 Native 模块开发（如音视频处理、图形渲染、游戏引擎扩展）中，Rust 开发者需要调用 Android 系统原生 C/C++ API。但传统的 FFI 绑定面临以下问题：

1. **版本不匹配**：现存的绑定库可能针对旧版 NDK 构建，缺乏 NDK r27 引入的新 API（如硬件缓冲区扩展、LLVM 18 新标头等）。
2. **过重包装**：许多上层库包含了高层抽象，引入了不必要的性能开销或设计限制。
3. **构建流程黑盒**：环境路径错乱时错误提示模糊，缺乏透明的 Trace/Info 级别编译日志。

### 1.2 设计目标

* **零成本抽象 (Zero-Cost Abstraction)**：仅导出原始 C 函数指针、结构体、联合体及常量映射，不增加任何运行期开销。
* **版本严格对齐**：完全基于 NDK `27.3.13750724` 官方 C 头文件自动生成，保持 1:1 API 覆盖率。
* **构建过程透明可追溯**：提供极其详尽的英文日志（Console Output）与中文全量源码注释，极大简化构建期的故障排查（Troubleshooting）。
* **Rust 2024 全面兼容**：遵循最新的 Rust 2024 Edition FFI 与 Unsafe 语法约束规范，确保无 Lint 告警。

---

## 2. 系统架构与工作流 (Architecture & Workflow)

整个 `raw-ndk-sys` 构建系统遵循标准的 Rust FFI Sys-crate 生成模式，采用 **编译期构建脚本驱动 (Build-script Driven)** 模式。

### 2.1 架构图

```
+-----------------------------------------------------------------------------------+
| Host Environment (macOS / Linux / Windows)                                        |
| Env Var: ANDROID_NDK_HOME => /path/to/android-ndk-r27c                             |
+-----------------------------------------------------------------------------------+
                                        |
                                        v
+-----------------------------------------------------------------------------------+
| Cargo Build Process (Rust 2024 Edition)                                           |
|                                                                                   |
|  1. build.rs                                                                      |
|     |-- Environment Check & Path Resolution                                       |
|     |-- Clang Sysroot & Target Architecture Resolution                            |
|     +-- Invoke bindgen (v0.72.1)                                                  |
|            |                                                                      |
|            v                                                                      |
|  2. wrapper.h  ----(Clang Parsing)---->  3. NDK r27 Headers                        |
|     (#include <android/*.h>)               ($ANDROID_NDK_HOME/toolchains/...)     |
|                                                    |                              |
|                                                    v                              |
|                                          4. OUT_DIR/bindings.rs                   |
|                                                    |                              |
|                                                    v                              |
|  5. src/lib.rs <------------------- include!(...)                                 |
+-----------------------------------------------------------------------------------+
                                        |
                                        v
+-----------------------------------------------------------------------------------+
| Downstream Dependents / Application (crates.io)                                   |
+-----------------------------------------------------------------------------------+

```

### 2.2 构建流控制 (Build Phase)

1. **环境探针期 (Probing)**：
* 读取环境变量 `ANDROID_NDK_HOME`。
* 检测当前宿主机操作系统平台标记（`darwin-x86_64` / `linux-x86_64` / `windows-x86_64`）。
* 推导并验证 LLVM 预编译 Sysroot 路径是否存在。


2. **代码生成期 (Generation)**：
* `bindgen` 读取 `wrapper.h` 作为根节点。
* 注入 Clang 参数：指定 `--sysroot` 与交叉编译目标（`-target aarch64-linux-android27`）。
* 输出标准的 Rust 模块结构体与 FFI 函数声明至 `$OUT_DIR/bindings.rs`。


3. **代码嵌入期 (Integration)**：
* `src/lib.rs` 通过 `include!` 宏引入生成的代码，同时关闭命名规范与 Unsafe 检查的相关 Lint。



---

## 3. 模块设计与源码规范 (Module Design & Source Code)

### 3.1 项目文件结构 (Directory Layout)

```
raw-ndk-sys/
├── Cargo.toml          # 包元信息与依赖定义
├── build.rs            # 构建期核心配置（含英文 Log 输出）
├── wrapper.h           # C 头文件入口引入节点
├── src/
│   └── lib.rs          # 库入口，包含针对 Rust 2024 的属性控制与测试用例
├── DESIGN.md           # 本设计文档
└── README.md           # 使用说明文档

```

---

### 3.2 配置文件规范 (`Cargo.toml`)

```toml
[package]
name = "raw-ndk-sys"
# 版本号强绑定 NDK 官方发布版本号
version = "27.3.13750724"
edition = "2024"
authors = ["Your Name <you@example.com>"]
description = "Raw FFI bindings for Android NDK version 27.3.13750724 generated via bindgen."
license = "MIT OR Apache-2.0"
repository = "https://github.com/your-username/raw-ndk-sys"
readme = "README.md"
keywords = ["android", "ndk", "ffi", "sys", "bindings"]
categories = ["external-ffi-bindings", "development-tools::ffi"]

[build-dependencies]
# 锁定 bindgen 0.72.1，确保对 Rust 2024 Edition 的解析器兼容性
bindgen = "0.72.1"

[dependencies]
# 裸绑定包不依赖额外运行库

```

---

### 3.3 构建脚本设计 (`build.rs`)

`build.rs` 承担环境推导与生成日志收集职责：

```rust
use std::env;
use std::path::{Path, PathBuf};

fn main() {
    // ------------------------------------------------------------------------
    // Step 1: 读取并验证 ANDROID_NDK_HOME 环境变量
    // ------------------------------------------------------------------------
    println!("cargo:warning=[raw-ndk-sys] Starting Android NDK binding generation...");

    let ndk_home = env::var("ANDROID_NDK_HOME").unwrap_or_else(|_| {
        println!("cargo:warning=[raw-ndk-sys] ERROR: Environment variable 'ANDROID_NDK_HOME' is not set.");
        println!("cargo:warning=[raw-ndk-sys] Please set ANDROID_NDK_HOME to your NDK 27.3.13750724 directory.");
        panic!("Environment variable ANDROID_NDK_HOME is missing.");
    });

    println!("[raw-ndk-sys] LOG: Located ANDROID_NDK_HOME at: {}", ndk_home);

    // 验证目标 NDK 版本路径有效性
    let ndk_path = Path::new(&ndk_home);
    if !ndk_path.exists() {
        println!("cargo:warning=[raw-ndk-sys] ERROR: The path specified in ANDROID_NDK_HOME does not exist: {}", ndk_home);
        panic!("Invalid NDK path.");
    }

    // ------------------------------------------------------------------------
    // Step 2: 根据当前编译宿主系统（Host OS）自动决定 NDK LLVM 工具链路径
    // ------------------------------------------------------------------------
    let host_tag = if cfg!(target_os = "macos") {
        "darwin-x86_64"
    } else if cfg!(target_os = "windows") {
        "windows-x86_64"
    } else {
        "linux-x86_64"
    };

    println!("[raw-ndk-sys] LOG: Detected host OS platform tag: {}", host_tag);

    // 拼接计算标准的 Sysroot 目录路径
    // 结构：$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/<host_tag>/sysroot
    let sysroot = ndk_path
        .join("toolchains")
        .join("llvm")
        .join("prebuilt")
        .join(host_tag)
        .join("sysroot");

    println!("[raw-ndk-sys] LOG: Computed NDK sysroot path: {}", sysroot.display());

    if !sysroot.exists() {
        println!("cargo:warning=[raw-ndk-sys] ERROR: Sysroot path not found at: {}", sysroot.display());
        println!("cargo:warning=[raw-ndk-sys] Please verify that NDK version 27.3.13750724 is fully installed.");
        panic!("NDK Sysroot missing.");
    }

    // ------------------------------------------------------------------------
    // Step 3: 配置 Cargo 的增量构建追踪依赖
    // ------------------------------------------------------------------------
    // 当 wrapper.h 或 build.rs 改变时，强制重新运行构建脚本
    println!("cargo:rerun-if-changed=wrapper.h");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=ANDROID_NDK_HOME");

    // ------------------------------------------------------------------------
    // Step 4: 配置 bindgen 0.72.1 并启动 C 头文件解析
    // ------------------------------------------------------------------------
    let target_triple = "aarch64-linux-android27"; // 对应 Android API Level 27 (Android 8.1+)
    println!("[raw-ndk-sys] LOG: Target triple configured for Clang: {}", target_triple);

    println!("[raw-ndk-sys] LOG: Invoking bindgen 0.72.1 to parse 'wrapper.h'...");

    let bindings = match bindgen::Builder::default()
        // 1. 指定输入的 C 入口头文件
        .header("wrapper.h")
        // 2. 传递给 Clang 编译器参数：指定 NDK sysroot 根路径
        .clang_arg(format!("--sysroot={}", sysroot.display()))
        // 3. 传递给 Clang 编译器参数：指定 Android 交叉编译目标架构及 API 等级
        .clang_arg("-target")
        .clang_arg(target_triple)
        // 4. 为导出的结构体自动衍生 Default Trait (如果可行)
        .derive_default(true)
        // 5. 允许在 unsafe 内执行 unsafe 操作（适配 Rust 2024 规范）
        .generate_impl_empty_heading(false)
        // 6. 执行绑定代码生成
        .generate()
    {
        Ok(b) => {
            println!("[raw-ndk-sys] LOG: Successfully generated C bindings via bindgen.");
            b
        }
        Err(err) => {
            println!("cargo:warning=[raw-ndk-sys] ERROR: Failed to generate Rust bindings from C headers!");
            println!("cargo:warning=[raw-ndk-sys] Clang execution failure details: {:?}", err);
            panic!("bindgen generation failed.");
        }
    };

    // ------------------------------------------------------------------------
    // Step 5: 将生成的 bindings.rs 写入 Cargo 临时输出目录 (OUT_DIR)
    // ------------------------------------------------------------------------
    let out_dir = env::var("OUT_DIR").expect("Cargo OUT_DIR environment variable is not defined.");
    let out_path = PathBuf::from(&out_dir).join("bindings.rs");

    println!("[raw-ndk-sys] LOG: Writing generated bindings to target path: {}", out_path.display());

    if let Err(e) = bindings.write_to_file(&out_path) {
        println!("cargo:warning=[raw-ndk-sys] ERROR: Failed to write 'bindings.rs' file to disk: {}", e);
        panic!("Failed to write bindings output.");
    }

    println!("[raw-ndk-sys] LOG: NDK 27.3.13750724 sys-crate binding generation finished successfully.");
}

```

---

### 3.4 C 语言导出的范围定义 (`wrapper.h`)

包含了应用开发中最常用和最高频的 Android 原生 API 范围：

```c
/**
 * wrapper.h - Android NDK (v27.3.13750724) 入口头文件
 * 此文件定义所有需要由 bindgen 扫描并转化为 Rust FFI 的 NDK C 头文件
 */

// Android 日志输出库 (对应 -landroid 或 liblog.so)
#include <android/log.h>

// Android 原生窗口管理库 (对应 ANativeWindow)
#include <android/native_window.h>

// Android Asset 资源管理器 (用于读取 app/src/main/assets 目录)
#include <android/asset_manager.h>

// Android 原生 Bitmap 像素处理操作接口
#include <android/bitmap.h>

// 原生 Hardware Buffer 管理接口 (Android 8.0/API 26+)
#include <android/hardware_buffer.h>

// CPU 架构功能与指令集特性检测接口
#include <android/cpu-features.h>

```

---

### 3.5 核心库实现 (`src/lib.rs`)

针对 Rust 2024 Edition 调整规则与测试套件：

```rust
//! # raw-ndk-sys
//! Android NDK `27.3.13750724` 原始 C FFI 绑定包。
//! 代码通过 `build.rs` 和 `bindgen 0.72.1` 自动生成。

// ----------------------------------------------------------------------------
// 属性配置 (Lint Suppressions)
// ----------------------------------------------------------------------------
// 关闭自动生成代码中不符合 Rust 风格规范的命名警告
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

// Rust 2024 Edition 对 unsafe 规范要求更加严格。
// 忽略生成的模版中可能涉及的内部 unsafe 逻辑告警。
#![allow(unsafe_op_in_unsafe_fn)]

// 忽略 Clippy 代码检查工具对自动生成代码的提示
#![allow(clippy::all)]

// ----------------------------------------------------------------------------
// 引入绑定的实现
// ----------------------------------------------------------------------------
// 使用 concat! 宏将 build.rs 写入到 OUT_DIR 中的 bindings.rs 导入到当前 crate 作用域。
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

// ----------------------------------------------------------------------------
// 自动化单元测试
// ----------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ndk_binding_types_loaded() {
        // 验证绑定是否生效：检查 AndroidLogPriority 类型的枚举值
        let priority = android_LogPriority::ANDROID_LOG_INFO;
        println!("[raw-ndk-sys-test] LOG: Successfully accessed Android NDK enum constant: priority = {:?}", priority);
        assert_eq!(priority as u32, 4);
    }
}

```

---

## 4. Rust 2024 Edition 适配与兼容性设计

1. **Unsafe 操作显式域划分**：Rust 2024 将 `unsafe_op_in_unsafe_fn` 级别的告警设置为默认激活，因此在 `src/lib.rs` 中增加了全局处理标头 `#![allow(unsafe_op_in_unsafe_fn)]`，确保下游调用方编译时无干扰警告。
2. **LLVM 18 配合度**：NDK r27 内置 Clang LLVM 18 工具链，`bindgen 0.72.1` 可无缝接入 LLVM 18 头文件的 AST 树，解析结构体中的新语法。

---

## 5. 发布与维护规范 (Release & Maintenance)

### 5.1 crates.io 发布流程

为保证打包包含所有必要文件，发布命令及步骤如下：

1. 设置本地 NDK 路径：
```bash
export ANDROID_NDK_HOME=$ANDROID_HOME/ndk/27.3.13750724

```


2. 运行单元测试：
```bash
cargo test -- -vv

```


3. 执行预构建打包演练：
```bash
cargo publish --dry-run

```


4. 正式推送：
```bash
cargo publish

```



### 5.2 长期维护指南

* **版本更新机制**：当 Google 发布 NDK `28.x` 或其他小版本修正时，需同步拉分支更新 `Cargo.toml` 中的版本号，并修正构建配置中的目标 API Level 路径。
* **扩展范围**：如果社区需要新增音频 (`SLES/OpenSLES.h`) 或图形 (`EGL/egl.h`) 接口，仅需在 `wrapper.h` 追加对应 `#include` 即可，零修改 `build.rs` 逻辑。