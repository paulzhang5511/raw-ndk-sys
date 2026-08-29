# Rust NDK 编译说明 (cargo-ndk)

本文档说明如何在 `demo/rust/` 目录下使用 `cargo-ndk` 编译 `libraw_ndk_demo.so`。

## 前置要求

| 工具 | 版本 | 路径 / 安装方式 |
|------|------|----------------|
| Rust toolchain | stable | https://rustup.rs |
| cargo-ndk | 2.x | `cargo install cargo-ndk` |
| Android NDK | 27.3.13750724 | `D:/software/Android/sdk/ndk/27.3.13750724` |
| LLVM (libclang) | 18+ | `D:\software\LLVM\bin` |
| Android target | aarch64 | `rustup target add aarch64-linux-android` |

## 环境变量

`.cargo/config.toml` 已固化以下环境变量，命令行和 Rust Rover 均可自动读取：

```toml
[env]
LIBCLANG_PATH = "D:\\software\\LLVM\\bin"
ANDROID_NDK_HOME = "D:/software/Android/sdk/ndk/27.3.13750724"
NDK_HOME = "D:/software/Android/sdk/ndk/27.3.13750724"

[build]
target = "aarch64-linux-android"

[target.aarch64-linux-android]
linker = "D:/software/Android/sdk/ndk/27.3.13750724/toolchains/llvm/prebuilt/windows-x86_64/bin/aarch64-linux-android29-clang.cmd"
```

如果需要在命令行手动指定，等价命令：

```powershell
$env:LIBCLANG_PATH = "D:\software\LLVM\bin"
$env:ANDROID_NDK_HOME = "D:\software\Android\sdk\ndk\27.3.13750724"
$env:NDK_HOME = "D:\software\Android\sdk\ndk\27.3.13750724"
```

## 编译命令

### Release (推荐，用于打包 APK)

```powershell
cd D:\GoogleAndroid\AndroidProj\RawSdkSys\demo\rust
cargo ndk -t arm64-v8a build --release
```

产物路径：
```
target/aarch64-linux-android/release/libraw_ndk_demo.so
```

### Debug

```powershell
cargo ndk -t arm64-v8a build
```

产物路径：
```
target/aarch64-linux-android/debug/libraw_ndk_demo.so
```

### 仅检查（不生成 .so）

```powershell
cargo check
```

### 清理

```powershell
cargo clean
```

## Gradle 自动集成

`app/build.gradle.kts` 中配置了两个 Gradle Task：

| Task | 作用 |
|------|------|
| `cargoBuildNdk` | 调用 `cargo ndk -t arm64-v8a build --release` 编译 .so |
| `copyNdkLib` | 将 .so 复制到 `app/src/main/jniLibs/arm64-v8a/` |

两个 Task 通过 `preBuild` 依赖自动触发：

```
preBuild → cargoBuildNdk → copyNdkLib → ... → assembleDebug
```

因此执行 `./gradlew.bat :app:assembleDebug` 会自动编译 Rust 代码并打包 .so 到 APK 中。

> **注意**：Gradle 的 UP-TO-DATE 检测不感知 Rust 源码变更。如果修改了 Rust 代码但 Gradle 显示 UP-TO-DATE，需要先 `cargo clean` 或 `./gradlew.bat :app:clean` 强制重新编译。

## Cargo.toml 关键配置

```toml
[lib]
crate-type = ["cdylib"]      # 生成动态链接库 .so
name = "raw_ndk_demo"        # 输出文件名: libraw_ndk_demo.so

[dependencies]
jni = "0.22"                 # JNI 类型定义（使用 jni::sys 原始指针）
raw-ndk-sys = { path = "../../raw-ndk-sys" }  # 本地路径依赖
```

## 编译目标说明

| 参数 | 值 | 含义 |
|------|-----|------|
| `-t arm64-v8a` / `--target aarch64-linux-android` | arm64-v8a | 64 位 ARM，对应 `arm64-v8a` ABI |
| API Level | 29 | Android 10，NDK 平台版本 |
| `--release` | 优化编译 | 体积小、性能好，用于发布 |

## 常见问题

### Q: Rust Rover 报 link.exe 链接失败（LNK2019 无法解析的外部符号）

**原因**：Rust Rover 默认用 host 目标 (x86_64-windows-msvc) 编译，MSVC link.exe 找不到 Android NDK 符号。

**解决**：`.cargo/config.toml` 中已设置 `[build] target = "aarch64-linux-android"`，确保 Rust Rover 使用交叉编译目标。如果仍报错，重启 Rust Rover 或执行 `cargo check` 刷新缓存。

### Q: bindgen 报 "LIBCLANG_PATH not set"

**解决**：确认 `.cargo/config.toml` 中 `[env] LIBCLANG_PATH` 路径正确，或手动 `$env:LIBCLANG_PATH = "D:\software\LLVM\bin"`。

### Q: Gradle 显示 cargoBuildNdk UP-TO-DATE 但 .so 未更新

**解决**：
```powershell
cd D:\GoogleAndroid\AndroidProj\RawSdkSys\demo\rust
cargo clean
cd D:\GoogleAndroid\AndroidProj\RawSdkSys\demo
.\gradlew.bat :app:clean :app:assembleDebug
```

### Q: 需要支持更多 ABI（如 x86_64 模拟器）

在 `cargo ndk` 命令中添加目标：
```powershell
rustup target add x86_64-linux-android
cargo ndk -t arm64-v8a -t x86_64 build --release
```
并在 `app/build.gradle.kts` 的 `abiFilters` 中添加 `"x86_64"`。
