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
// 忽略生成的模板中可能涉及的内部 unsafe 逻辑告警。
#![allow(unsafe_op_in_unsafe_fn)]

// 忽略 Clippy 代码检查工具对自动生成代码的提示
#![allow(clippy::all)]

// ----------------------------------------------------------------------------
// 引入绑定的实现
// ----------------------------------------------------------------------------
// 将 build.rs 写入 OUT_DIR 中的 bindings.rs 导入到当前 crate 作用域。
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

// ----------------------------------------------------------------------------
// 自动化单元测试
// ----------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ndk_binding_types_loaded() {
        // 验证绑定是否生效：检查 android_LogPriority 枚举常量
        // （bindgen 将 C 匿名枚举生成为 u32 别名 + 同前缀常量）
        let priority: android_LogPriority = android_LogPriority_ANDROID_LOG_INFO;
        println!(
            "[raw-ndk-sys-test] LOG: Successfully accessed Android NDK enum constant: priority = {}",
            priority
        );
        assert_eq!(priority, 4);
    }
}
