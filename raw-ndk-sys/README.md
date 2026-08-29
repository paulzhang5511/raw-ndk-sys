# raw-ndk-sys

Android NDK `27.3.13750724` 的原始 C FFI 绑定（sys-crate），通过 `bindgen 0.72.1` 在构建期从 NDK 官方头文件自动生成。

- **零成本抽象**：仅导出原始 C 函数声明、结构体与常量映射，无任何运行时开销；
- **版本严格对齐**：crate 版本号与 NDK 官方发布版本号一一对应；
- **Rust 2024 兼容**：Edition 2024，编译无 Lint 告警。

## 绑定范围

`wrapper.h` 中启用的全部头文件均会被 bindgen 扫描，覆盖以下域：

| 域 | 头文件 | 对应系统库 |
|---|---|---|
| android 平台 | `api-level`、`asset_manager(_jni)`、`bitmap`、`choreographer`、`configuration`、`data_space`、`dlext`、`fdsan`、`file_descriptor_jni`、`font`、`font_matcher`、`hardware_buffer(_jni)`、`hdr_metadata`、`imagedecoder`、`input`、`keycodes`、`log`、`looper`、`multinetwork`、`native_activity`、`native_window(_jni)`、`NeuralNetworks(Types)`、`obb`、`performance_hint`、`permission_manager`、`rect`、`sensor`、`set_abort_message`、`sharedmem(_jni)`、`storage_manager`、`surface_texture(_jni)`、`sync`、`system_fonts`、`trace`、`versioning`、`window` | `libandroid.so` / `liblog.so` / `libjnigraphics.so` / `libneuralnetworks.so` |
| aaudio | `AAudio.h` | `libaaudio.so` |
| amidi | `AMidi.h` | `libamidi.so` |
| camera | `NdkCamera*.h`（8 个头文件） | `libcamera2ndk.so` |
| media | `NdkImage*.h`、`NdkMedia*.h`（10 个头文件） | `libmediandk.so` |

> binder 系列、AIDL 桥接、legacy inlines、surface_control、thermal、persistable_bundle 等头文件当前在 `wrapper.h` 中以注释形式保留，后续可按需启用。`cpu-features.h` 不在范围内（其符号由 NDK 源码模块提供，无预编译产物）。

## 环境要求

- Android NDK `27.3.13750724`
- 构建前设置环境变量：

```bash
export ANDROID_NDK_HOME=/path/to/ndk/27.3.13750724
```

未设置或路径无效时，构建脚本会输出明确的错误诊断信息。

## 支持的 Target

| Rust target | Clang triple |
|---|---|
| `aarch64-linux-android` | `aarch64-linux-android29` |
| `armv7-linux-androideabi` | `armv7-linux-androideabi29` |
| `x86_64-linux-android` | `x86_64-linux-android29` |

> `i686-linux-android` 暂不支持。API Level 统一为 29（Android 10+）。

交叉构建示例（仓库已附带 `.cargo/config.toml` 链接器配置）：

```bash
rustup target add aarch64-linux-android
cargo build --target aarch64-linux-android
```

## 构建与测试

```bash
cargo build
cargo test -- --nocapture
cargo clippy --all-targets
```

宿主侧构建仅用于绑定生成与冒烟测试（回退使用 aarch64 triple 生成绑定）。

## 链接库

构建时（仅 Android 目标）自动发射以下链接指令，下游无需手工配置：
`android`、`log`、`jnigraphics`、`mediandk`、`aaudio`、`amidi`、`camera2ndk`、`neuralnetworks`。

## 版本策略

crate 版本号与 NDK 发布版本强绑定。NDK 大版本升级（如 28.x）将对应新的 crate 主版本。

## License

MIT OR Apache-2.0
