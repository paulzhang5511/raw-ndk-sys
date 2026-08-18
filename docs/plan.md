# Implementation Plan: raw-ndk-sys — NDK 27 原始 FFI 绑定库

> 依据规格：[`docs/spec.md`](./spec.md)（Phase 1 已评审通过，无未决问题）
> 来源需求：[`docs/prd.md`](./prd.md)
> 状态：待人工评审（Phase 2/3: Plan + Tasks）

## Overview

在现有空壳 crate 上实现完整的 build-script 驱动绑定生成管线：`Cargo.toml`（锁定 bindgen =0.72.1）→ `wrapper.h`（6 个 NDK 头文件）→ `build.rs`（环境探测、多目标 triple 推导、bindgen 生成、链接指令）→ `src/lib.rs`（Lint 抑制 + `include!` + 冒烟测试）。最终在本机 macOS 宿主上完成四个 Android triple（API 29）的绑定生成验证。

**本机环境事实（规划期已核查）：**
- NDK 路径：`/Users/paulzhang/Library/Android/sdk/ndk/27.3.13750724`，host tag = `darwin-x86_64`；
- sysroot 库目录名：`aarch64-linux-android` / `arm-linux-androideabi`（注意不是 `armv7-`）/ `i686-linux-android` / `x86_64-linux-android`；
- 工具链：cargo/rustc 1.95.0（支持 edition 2024）；已安装 targets：`aarch64-linux-android`、`armv7-linux-androideabi`、`x86_64-linux-android`；**缺 `i686-linux-android`**。

## Architecture Decisions

- **遵循规格 D1–D6 全部决策**，此处仅补充实现层决定：
- **host 侧测试不链接 Android 库**：冒烟测试只引用枚举常量（无 extern fn 调用），host 平台 `cargo test` 不会触发链接失败；
- **交叉构建链接器配置**：通过 `.cargo/config.toml` 为每个 Android target 指定 NDK 自带 clang 作为 linker（`$NDK/toolchains/llvm/prebuilt/darwin-x86_64/bin/<triple>29-clang`），否则 `cargo build --target` 在链接阶段失败；
- **i686 target 缺失**：~~验收前执行 `rustup target add i686-linux-android`~~ 实施期决议：i686 暂不支持，不再安装；
- **libdir 映射独立于 triple**：triple（clang `-target` 参数）与 sysroot 库目录名不一致（armv7 vs arm），`build.rs` 需维护两套映射。

---

## Task List

### Phase 1: Foundation（宿主侧端到端管线）

- [ ] **Task 1: Cargo.toml 元信息与依赖锁定**
  - Description: 按规格改写 `Cargo.toml`：version = "27.3.13750724"、edition 2024、description/license/keywords/categories，`[build-dependencies] bindgen = "=0.72.1"`，无 runtime 依赖；不填 authors/repository（评审决议 3）。
  - Acceptance: [ ] version 为 `27.3.13750724`；[ ] bindgen 严格锁定 `=0.72.1`；[ ] `[dependencies]` 为空
  - Verify: `cargo metadata --format-version 1 | grep -o '"version":"27.3.13750724"'` 命中
  - Files: `Cargo.toml`
  - Scope: XS（1 文件）｜Dependencies: None

- [ ] **Task 2: wrapper.h 绑定范围入口**
  - Description: 创建 `wrapper.h`，按规格 MVP 范围 `#include` 六个头文件（log / native_window / asset_manager / bitmap / hardware_buffer / cpu-features），每个 include 附中文用途注释。
  - Acceptance: [ ] 六个 `#include <android/*.h>` 齐全且顺序与规格表格一致
  - Verify: 人工核对规格绑定范围表；（编译验证由 Task 4 覆盖）
  - Files: `wrapper.h`
  - Scope: XS｜Dependencies: None（可与 Task 1 并行）

- [ ] **Task 3: build.rs 环境探测与诊断日志**
  - Description: 实现 build.rs 第一阶段：读取并校验 `ANDROID_NDK_HOME`（缺失/无效时 `cargo:warning` 输出诊断后 panic）→ host OS tag 推导（darwin/linux/windows-x86_64）→ sysroot 路径拼接与存在性校验 → 声明三条 rerun-if 指令。所有日志带 `[raw-ndk-sys] LOG:` 前缀，分节注释。
  - Acceptance: [ ] `ANDROID_NDK_HOME` 未设置时构建失败且提示明确；[ ] 路径不存在时 panic 信息含实际路径；[ ] rerun-if-changed/env-changed 三条齐全
  - Verify: `unset ANDROID_NDK_HOME && cargo build`（预期失败+指引）；`export ANDROID_NDK_HOME=/Users/paulzhang/Library/Android/sdk/ndk/27.3.13750724` 后探测日志正确打印
  - Files: `build.rs`
  - Scope: S｜Dependencies: Task 1

- [ ] **Task 4: bindgen 绑定生成（宿主侧 aarch64 回退）**
  - Description: 实现 build.rs 生成期：bindgen Builder 读取 `wrapper.h`，注入 `--sysroot` 与 `-target aarch64-linux-android29`（本任务先用固定 triple，多目标推导在 Task 6），配置 `.derive_default(true)`、`.layout_tests(false)`（规格 D3 修正项），生成失败时输出错误详情后 panic；写入 `$OUT_DIR/bindings.rs`。
  - Acceptance: [ ] `cargo build` 成功且 `$OUT_DIR/bindings.rs` 存在；[ ] bindings 含 `android_LogPriority`、`ANativeWindow`、`AAssetManager`、`AndroidBitmap_lockPixels`、`AHardwareBuffer_allocate`、`android_getCpuFamily` 六个代表性符号
  - Verify: `cargo build -vv` 观察生成日志；`grep -c "ANativeWindow" target/debug/build/raw-ndk-sys-*/out/bindings.rs`
  - Files: `build.rs`
  - Scope: S｜Dependencies: Task 2, Task 3

- [ ] **Task 5: src/lib.rs 库入口与冒烟测试**
  - Description: 重写 `src/lib.rs`：crate 级文档注释、五条 Lint 抑制属性（规格 Code Style 示例）、`include!(concat!(env!("OUT_DIR"), "/bindings.rs"))`；删除现有 `add()` 脚手架；测试模块断言 `android_LogPriority::ANDROID_LOG_INFO as u32 == 4`。
  - Acceptance: [ ] 编译零警告；[ ] 冒烟测试通过
  - Verify: `cargo test -- --nocapture` 全绿；`cargo clippy --all-targets` 零警告
  - Files: `src/lib.rs`
  - Scope: S｜Dependencies: Task 4

### Checkpoint: Foundation
- [ ] `cargo build` / `cargo test -- --nocapture` / `cargo clippy --all-targets` 在宿主侧全部通过、零警告
- [ ] 对照规格 Success Criteria 第 1–6 条逐条勾选（第 7 条多目标除外）
- [ ] **人工评审后再进入 Phase 2**

### Phase 2: 多目标与链接

- [ ] **Task 6: D5 多目标 triple 推导**
  - Description: `build.rs` 读取 `CARGO_CFG_TARGET_OS`/`CARGO_CFG_TARGET_ARCH`，按规格 D5 映射表推导 clang triple（aarch64/arm/x86/x86_64 → 对应 29 后缀 triple）；非 Android 目标回退 `aarch64-linux-android29` 并打印警告。同步创建 `.cargo/config.toml`，为 Android target 配置 NDK clang 作为 linker。
  - **实施期决议**：i686-linux-android 暂不支持，验收范围收敛为 aarch64 / armv7 / x86_64 三个 target；`build.rs` 保留 x86 分支，`.cargo/config.toml` 不含 i686 条目。
  - Acceptance: [x] `cargo build --target aarch64-linux-android` / `armv7-linux-androideabi` / `x86_64-linux-android` 成功；[ ] 构建日志打印推导出的 triple；[ ] host 原生构建回退行为有警告日志
  - Verify: 三个 target 逐一 `cargo build --target <t>`（已完成）
  - Files: `build.rs`、`.cargo/config.toml`
  - Scope: S｜Dependencies: Checkpoint 1

- [ ] **Task 7: D6 链接指令与库搜索路径**
  - Description: `build.rs` 发射 `cargo:rustc-link-lib=android/log/jnigraphics/mediandk` 与 `cargo:rustc-link-search=native=$SYSROOT/usr/lib/<libdir>/29`；维护 triple→libdir 映射（armv7 triple 对应 `arm-linux-androideabi` 目录）。不发射 `-lcpu-features`（规格 D6 已知限制）。
  - Acceptance: [ ] `cargo build --target <t> -vv` 输出含全部四条 link-lib 与正确 link-search；[ ] libdir 映射对 armv7 正确
  - Verify: 四个 target 构建成功且日志核对链接指令
  - Files: `build.rs`
  - Scope: S｜Dependencies: Task 6

### Checkpoint: 多目标
- [ ] 规格 Success Criteria 第 7 条达成：四个 triple 均可 `cargo build --target` 完成绑定生成
- [ ] 宿主侧 `cargo test` 仍全绿（多目标逻辑未破坏 host 回退路径）

### Phase 3: 文档与发布准备

- [ ] **Task 8: README.md 使用文档**
  - Description: 编写 README：crate 定位、环境变量设置、支持 target 列表、构建/测试命令、cpu-features 下游处理说明（规格 D6）、版本号与 NDK 对齐策略。
  - Acceptance: [ ] 包含 ANDROID_NDK_HOME 设置说明；[ ] 包含 cpu-features 已知限制说明
  - Verify: 人工审阅；`cargo package --list` 确认 README 被包含
  - Files: `README.md`
  - Scope: S｜Dependencies: Checkpoint 2

- [ ] **Task 9: 发布演练（dry-run）**
  - Description: 执行 `cargo publish --dry-run`（等价 `cargo package` 全量校验），确认打包文件清单完整、无缺失文件警告。**不执行真实 publish**（规格 Boundaries: Ask first）。
  - Acceptance: [ ] dry-run 零错误；[ ] 打包清单包含 Cargo.toml/build.rs/wrapper.h/src/lib.rs/README.md
  - Verify: `cargo publish --dry-run` 输出人工核对
  - Files: 无（只读验证）
  - Scope: XS｜Dependencies: Task 8

### Checkpoint: Complete
- [ ] 规格 Success Criteria 1–7 全部达成
- [ ] `git status` 确认无 `bindings.rs` 产物或本地路径泄漏进代码
- [ ] 交付人工终审

---

## Risks and Mitigations

| Risk | Impact | Mitigation |
|------|--------|------------|
| bindgen 依赖 libclang，macOS 未装时构建失败 | High | Task 4 失败时按报错安装：`brew install llvm` 并设 `LIBCLANG_PATH`；这是首个暴露点，尽早验证 |
| 交叉构建缺 linker 配置导致链接失败 | High | Task 6 已把 `.cargo/config.toml` 纳入交付物，使用 NDK 自带 `<triple>29-clang` |
| i686 target 未安装 | Low | 已决议暂不支持 i686，风险关闭 |
| armv7 triple 与 sysroot 目录名不一致导致 link-search 错误 | Med | Task 7 独立维护 triple→libdir 映射，验收用 `-vv` 日志核对 |
| host 侧测试意外链接 Android 符号失败 | Low | 冒烟测试只用枚举常量；若未来加函数级测试需改为仅 Android target 运行（`#[cfg(target_os = "android")]`） |
| bindgen 0.72.1 对 LLVM 18 头文件解析产生意外告警 | Med | `.layout_tests(false)` + lib.rs 全局 allow；仍有问题则升级决策需先询问 |

## Parallelization Opportunities

- **可并行**：Task 1 与 Task 2（互不依赖）；Task 8 的文档骨架可在 Phase 2 期间预写；
- **必须串行**：Task 3→4→5（管线递进依赖）；Task 6→7（多目标是链接路径的前提）。

## Open Questions

（无——规格阶段已全部确认；如 Task 4 触发 libclang 缺失，安装方案需用户确认后执行。）
