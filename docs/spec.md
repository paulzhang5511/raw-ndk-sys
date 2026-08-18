# Spec: raw-ndk-sys — Android NDK 27 原始 FFI 绑定库

> 来源需求：[`docs/prd.md`](./prd.md)（`raw-ndk-sys` 架构与设计文档）
> 状态：待人工评审（Phase 1: Specify）

---

## Objective（目标）

为 Rust 生态提供轻量、透明、无额外抽象的 **Android NDK `27.3.13750724` 原始 C FFI 绑定（sys-crate）**。

**解决的痛点：**
1. 现有绑定库版本陈旧，缺失 NDK r27 新 API；
2. 上层库过度封装，引入不必要的性能开销；
3. 构建流程黑盒，环境错误时排障困难。

**核心设计目标：**
- **零成本抽象**：仅导出原始 C 函数声明、结构体、常量映射，无运行期开销；
- **版本严格对齐**：基于 NDK `27.3.13750724` 官方 C 头文件由 bindgen 自动生成；
- **构建透明可追溯**：构建脚本输出详尽的英文日志，错误路径给出明确的中文/英文诊断提示；
- **Rust 2024 兼容**：符合 Rust 2024 Edition 的 FFI 与 unsafe 规范，编译无 Lint 告警。

**目标用户**：需要直接调用 Android 原生 C API 的 Rust 开发者（音视频、图形渲染、游戏引擎扩展等场景），以及在此 sys-crate 之上构建 safe 封装的上层 crate 作者。

**绑定范围（实施期第二次评审后扩展）**：以 `wrapper.h` 实际清单为准，覆盖 android 平台（约 45 个头文件，含 api-level / asset_manager(_jni) / bitmap / choreographer / configuration / data_space / dlext / fdsan / font(_matcher) / hardware_buffer(_jni) / hdr_metadata / imagedecoder / input / keycodes / log / looper / multinetwork / native_activity / native_window(_jni) / NeuralNetworks(Types) / obb / performance_hint / permission_manager / rect / sensor / set_abort_message / sharedmem(_jni) / storage_manager / surface_texture(_jni) / sync / system_fonts / trace / versioning / window 等）、`aaudio/AAudio.h`、`amidi/AMidi.h`、camera（8 个 NdkCamera* 头文件）、media（10 个 NdkImage*/NdkMedia* 头文件）。binder 系列、AIDL 桥接、legacy inlines、surface_control、thermal、persistable_bundle 以注释保留；`cpu-features.h` 移出范围（无预编译产物）。

后续扩展仅需在 `wrapper.h` 追加 `#include`（可能需同步补充链接库，见 D6）。

---

## Tech Stack（技术栈）

| 项          | 选型                                                | 说明                              |
| ----------- | --------------------------------------------------- | --------------------------------- |
| 语言        | Rust, Edition **2024**                              | 严格 unsafe 规范适配              |
| 绑定工具    | `bindgen` **=0.72.1**（build-dependency，严格锁定） | 兼容 NDK r27 内置的 Clang/LLVM 18 |
| NDK         | `27.3.13750724`                                     | 版本号强绑定 crate 版本           |
| API Level   | **29**（Android 10+）                               | 全部目标 triple 统一使用 29       |
| 目标 triple | 多目标（见 D5）                                     | build.rs 按 CARGO_CFG_TARGET_ARCH 推导 |
| 环境变量    | `ANDROID_NDK_HOME`                                  | 构建必需，缺失时 panic 并给出指引 |
| 运行依赖    | 无                                                  | 裸绑定包不依赖任何运行库          |

---

## Commands（命令）

```bash
# 前置：设置 NDK 路径（构建必需）—— 本机环境已确认路径：
export ANDROID_NDK_HOME=/Users/paulzhang/Library/Android/sdk/ndk/27.3.13750724

# 构建（触发 build.rs → bindgen 生成绑定）
cargo build

# 交叉构建示例（需 rustup target，如 aarch64）
rustup target add aarch64-linux-android
cargo build --target aarch64-linux-android

# 测试
cargo test -- --nocapture

# Lint（生成代码已全局 allow，要求零告警）
cargo clippy --all-targets

# 发布演练 / 正式发布
cargo publish --dry-run
cargo publish
```

注意：所有 cargo 命令均依赖 `ANDROID_NDK_HOME` 已正确设置，且 host 为 macOS/Linux/Windows x86_64。

---

## Project Structure（项目结构）

```
raw-ndk-sys/
├── Cargo.toml          # 包元信息与依赖定义（version = "27.3.13750724"）
├── build.rs            # 构建脚本：环境探测 → bindgen 生成 → 写入 OUT_DIR（含详尽英文日志）
├── wrapper.h           # C 头文件入口：#include 全部目标 NDK 头文件
├── src/
│   └── lib.rs          # 库入口：Lint 抑制属性 + include!(OUT_DIR/bindings.rs) + 单元测试
├── docs/
│   ├── prd.md          # 需求/设计文档
│   └── spec.md         # 本规格文档
└── README.md           # 使用说明
```

生成产物 `$OUT_DIR/bindings.rs` 不入库、不手写、不修改。

---

## Code Style（代码风格）

**约定：**
- `build.rs` 中每个步骤用 `// ---- Step N: ... ----` 分节注释；日志统一前缀 `[raw-ndk-sys] LOG:`，错误用 `cargo:warning=[raw-ndk-sys] ERROR:` 输出后再 `panic!`；
- `src/lib.rs` 顶部集中放置 Lint 抑制属性，中文注释说明每条原因；
- 手写代码遵循标准 Rust 风格（snake_case），生成代码的命名告警全部 allow。

**示例（`src/lib.rs` 关键片段）：**

```rust
//! # raw-ndk-sys
//! Android NDK `27.3.13750724` 原始 C FFI 绑定包。
//! 代码通过 `build.rs` 和 `bindgen 0.72.1` 自动生成。

// 关闭自动生成代码中不符合 Rust 风格规范的命名警告
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
// Rust 2024 Edition 对 unsafe 规范要求更严格，忽略生成代码中的相关告警
#![allow(unsafe_op_in_unsafe_fn)]
// 忽略 Clippy 对自动生成代码的提示
#![allow(clippy::all)]

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
```

---

## Key Design Decisions（关键设计决策）

### D1: Build-script 驱动的生成模式
`build.rs` 三阶段执行：
1. **环境探针期**：读取并校验 `ANDROID_NDK_HOME` → 检测宿主 OS（`darwin-x86_64` / `linux-x86_64` / `windows-x86_64`）→ 推导并验证 `$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/<host_tag>/sysroot` 存在；
2. **代码生成期**：bindgen 以 `wrapper.h` 为根，注入 `--sysroot=<sysroot>` 与 `-target <triple>`（由 D5 推导），输出至 `$OUT_DIR/bindings.rs`；
3. **代码嵌入期**：`src/lib.rs` 通过 `include!` 引入。

### D2: 增量构建追踪
`build.rs` 声明 `cargo:rerun-if-changed=wrapper.h`、`cargo:rerun-if-changed=build.rs`、`cargo:rerun-if-env-changed=ANDROID_NDK_HOME`。

### D3: 对 PRD 代码的修正（重要偏差记录）
| PRD 原文                              | 问题                                         | 规格修正                                                                               |
| ------------------------------------- | -------------------------------------------- | -------------------------------------------------------------------------------------- |
| `.generate_impl_empty_heading(false)` | bindgen 0.72.1 **不存在此 API**              | 替换为 `.layout_tests(false)`（避免宿主侧生成依赖目标布局的测试）                      |
| `cargo test -- -vv`                   | libtest 无 `-vv` 标志，仅 `--nocapture` 有效 | 命令改为 `cargo test -- --nocapture`（如需详尽输出用 `cargo test -vv -- --nocapture`） |
| PRD 未声明链接库                      | 下游无法链接 FFI 符号                        | `build.rs` 追加 `cargo:rustc-link-lib=android`、`log`、`jnigraphics`、`mediandk`（见 D6） |
| PRD 测试用 `android_LogPriority::ANDROID_LOG_INFO` | bindgen 将 C 匿名枚举生成为 `u32` 别名 + 同前缀常量，无关联项语法 | 测试改用常量 `android_LogPriority_ANDROID_LOG_INFO`（实施期验证确认） |
| PRD 假定 `cpu-features.h` 在 sysroot | 该头文件位于 NDK 源码模块 `sources/android/cpufeatures`，sysroot 中不存在 | 曾用别名目录方案解决；后因范围扩展时 `cpu-features.h` 移出绑定范围，相关暂存逻辑已从 `build.rs` 移除 |

### D4: Rust 2024 适配
全局 `#![allow(unsafe_op_in_unsafe_fn)]` 处理 Rust 2024 默认激活的 unsafe 告警；bindgen 0.72.1 原生支持解析 LLVM 18 头文件。

### D5: 多目标 triple 支持（评审决议）
API Level 统一为 **29**（由 PRD 的 27 上调）。`build.rs` 读取 Cargo 提供的 `CARGO_CFG_TARGET_OS` / `CARGO_CFG_TARGET_ARCH` 环境变量推导 triple：

| CARGO_CFG_TARGET_ARCH | Clang target triple          |
| --------------------- | ---------------------------- |
| `aarch64`             | `aarch64-linux-android29`    |
| `arm`                 | `armv7-linux-androideabi29`  |
| `x86`                 | `i686-linux-android29`       |
| `x86_64`              | `x86_64-linux-android29`     |

非 Android 目标（如宿主机原生编译跑测试）回退使用 `aarch64-linux-android29` 并记录警告日志。

**范围收敛（实施期决议）**：`i686-linux-android` 暂不支持，当前支持三个 target（aarch64 / armv7 / x86_64）；`build.rs` 保留 `x86` 映射分支以便后续低成本补充，`.cargo/config.toml` 不含 i686 条目。

### D6: 链接库清单（评审决议：支持更全；范围扩展后更新）
`build.rs` 仅在 `target_os == "android"` 时发射以下链接指令（避免宿主侧测试链接失败）：
- `cargo:rustc-link-lib=android`（ANativeWindow / AAssetManager / AHardwareBuffer / ANativeActivity / ASensor 等）；
- `cargo:rustc-link-lib=log`（`__android_log_*`）；
- `cargo:rustc-link-lib=jnigraphics`（`AndroidBitmap_*` / `AImageDecoder_*`）；
- `cargo:rustc-link-lib=mediandk`（`NdkMedia*` / `NdkImage*`）；
- `cargo:rustc-link-lib=aaudio`（`AAudio*`）；
- `cargo:rustc-link-lib=amidi`（`AMidi*`）；
- `cargo:rustc-link-lib=camera2ndk`（`ACamera*`）；
- `cargo:rustc-link-lib=neuralnetworks`（`ANeuralNetworks*`）；
- `cargo:rustc-link-search=native=$SYSROOT/usr/lib/<libdir>/29`（提供系统库搜索路径）。

`cpu-features` 不在绑定范围内，无需处理。

### D7: docs.rs 构建适配（评审批准）
docs.rs 构建环境不提供 NDK、也不会设置 `ANDROID_NDK_HOME`，导致其自动构建失败。`build.rs` 在检测到 `DOCS_RS` 环境变量（docs.rs 构建时注入）时：跳过环境探测与 bindgen 生成，仅向 `$OUT_DIR/bindings.rs` 写入占位注释后提前返回；本地真实构建路径不受影响。

---

## Testing Strategy（测试策略）

- **框架**：Rust 内置 `#[cfg(test)]` 单元测试，位于 `src/lib.rs`；
- **测试层级**：sys-crate 无业务逻辑，测试仅验证"绑定编译通过且关键符号布局正确"：
  - 冒烟测试：访问 `android_LogPriority::ANDROID_LOG_INFO` 并断言其值为 `4`；
- **运行约束**：测试在**宿主平台**编译运行，但绑定以 Android triple 生成——仅允许使用不依赖目标 ABI 大小的断言（枚举值、类型存在性），不做 `size_of` 跨平台断言；
- **验收命令**：`cargo build && cargo test -- --nocapture`，全程零警告。

---

## Boundaries（边界）

**Always（始终执行）：**
- 构建前确认 `ANDROID_NDK_HOME` 指向 NDK `27.3.13750724`；
- `build.rs` 所有用户可见错误信息通过 `cargo:warning` 输出诊断上下文后再 panic；
- 生成代码只做 `include!`，不手工编辑 `$OUT_DIR/bindings.rs`；
- 提交前 `cargo build && cargo test && cargo clippy` 零告警。

**Ask first（先询问）：**
- 新增/移除 `wrapper.h` 中的头文件（改变绑定范围）；
- 变更目标 triple 或 API Level；
- 升级 bindgen / Rust edition；
- 执行 `cargo publish` 正式发布；
- 引入任何 runtime 依赖。

**Never（禁止）：**
- 在绑定层添加任何 safe 抽象、封装或运行时逻辑；
- 将 `bindings.rs` 生成产物提交进版本库；
- 在**代码（`build.rs` / `src/`）**中硬编码本地绝对路径（文档中记录本机 NDK 路径属例外，已获确认）；
- 使用未锁定的 bindgen 版本。

---

## Success Criteria（成功标准）

1. `export ANDROID_NDK_HOME=/Users/paulzhang/Library/Android/sdk/ndk/27.3.13750724` 后，`cargo build` 在 macOS 宿主上一次成功，`$OUT_DIR/bindings.rs` 生成且包含绑定范围内各域的代表性符号（如 `android_LogPriority_ANDROID_LOG_INFO`、`ANativeWindow`、`AAssetManager`、`AAudioStreamBuilder_open`、`ACameraManager_create`、`ANeuralNetworksCompilation_create`、`AMidiOutputPort_open`、`AMediaCodec_createCodecByName`、`AImageReader_new`）；
2. `cargo test -- --nocapture` 全部通过，包含枚举值冒烟测试；
3. `cargo clippy --all-targets` 零警告；
4. `ANDROID_NDK_HOME` 未设置或路径无效时，构建失败且错误信息明确指出缺失项与修复指引；
5. `Cargo.toml` 版本号为 `27.3.13750724`，bindgen 锁定 `=0.72.1`，无任何 runtime 依赖；
6. 修改 `wrapper.h` 后重新构建会触发 bindgen 重新生成（增量追踪生效）；
7. 三个 Android triple（aarch64 / armv7 / x86_64，API 29）均能通过 `cargo build --target <triple>` 完成绑定生成（配合 `rustup target add` 与交叉链接器）；i686 暂不支持（实施期决议）。

---

## Resolved Questions（已确认决议）

1. **多目标支持**：✅ 需要。支持 NDK 标准 triple，且 API Level 由 27 上调至 **29**（见 D5）；实施期进一步收敛：i686 暂不支持；
2. **链接库清单**：✅ 支持更全：`android` / `log` / `jnigraphics` / `mediandk` + sysroot 库搜索路径；`cpu-features` 因 NDK 无预编译产物，文档说明下游处理（见 D6）；
3. **crate 元信息**：✅ 不需要补充 `authors` / `repository`，保持 Cargo 默认/最小元信息。

## Open Questions（待确认问题）

（无——上述问题均已在评审中确认）
