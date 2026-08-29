//! # raw-ndk-sys
//! Android NDK `27.3.13750724` raw C FFI bindings.
//!
//! Bindings are pre-generated from NDK headers via `bindgen 0.72.1` and shipped
//! inside the crate (`src/bindings.rs`). This ensures `cargo doc` and docs.rs
//! produce correct documentation without requiring an Android NDK installation.
//!
//! To regenerate bindings locally (requires `ANDROID_NDK_HOME`):
//! ```text
//! RAW_NDK_SYS_REGENERATE=1 cargo build
//! ```

// ----------------------------------------------------------------------------
// Lint suppressions for auto-generated code
// ----------------------------------------------------------------------------
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(unsafe_op_in_unsafe_fn)]
#![allow(overflowing_literals)]
#![allow(clippy::all)]
#![allow(rustdoc::broken_intra_doc_links)]
#![allow(rustdoc::invalid_html_tags)]
#![doc = include_str!("../README.md")]

// ----------------------------------------------------------------------------
// Include bindings
// ----------------------------------------------------------------------------
// Use pre-generated bindings by default. When RAW_NDK_SYS_REGENERATE is set,
// build.rs writes fresh bindings to OUT_DIR and we pick those up instead.
#[cfg(not(feature = "regenerate"))]
include!("bindings.rs");

#[cfg(feature = "regenerate")]
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

// ----------------------------------------------------------------------------
// Smoke test
// ----------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ndk_binding_types_loaded() {
        let priority: android_LogPriority = android_LogPriority_ANDROID_LOG_INFO;
        assert_eq!(priority, 4);
    }
}
