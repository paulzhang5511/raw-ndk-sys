use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    // ------------------------------------------------------------------------
    // Step 1: 读取并验证 ANDROID_NDK_HOME 环境变量
    // ------------------------------------------------------------------------
    println!("cargo:warning=[raw-ndk-sys] Starting Android NDK binding generation...");

    // ------------------------------------------------------------------------
    // Step 0: docs.rs 构建适配（规格 D7）
    // ------------------------------------------------------------------------
    // docs.rs 构建时注入 DOCS_RS=1，且其环境不提供 NDK。
    // 此时跳过环境探测与 bindgen 生成，仅写入占位 bindings.rs，
    // 使 docs.rs 仍能完成文档构建（绑定内容仅由本地真实构建生成）。
    if env::var("DOCS_RS").is_ok() {
        println!("[raw-ndk-sys] LOG: DOCS_RS detected; skipping NDK probing and binding generation (documentation-only build).");
        let out_dir = env::var("OUT_DIR").expect("Cargo OUT_DIR environment variable is not defined.");
        let out_path = PathBuf::from(&out_dir).join("bindings.rs");
        fs::write(
            &out_path,
            "// Empty bindings: generated on docs.rs, where the Android NDK is unavailable.\n",
        )
        .expect("Failed to write placeholder bindings.rs for docs.rs build.");
        return;
    }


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
    // 根据 Cargo 提供的目标环境变量推导 Clang target triple（规格 D5）；
    // 宿主侧原生构建（如 cargo test）无 Android 目标上下文，回退至 aarch64
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let target_triple = if target_os == "android" {
        match target_arch.as_str() {
            "aarch64" => "aarch64-linux-android29",
            "arm" => "armv7-linux-androideabi29",
            "x86" => "i686-linux-android29",
            "x86_64" => "x86_64-linux-android29",
            other => {
                println!("cargo:warning=[raw-ndk-sys] WARNING: Unsupported Android target arch '{}', falling back to aarch64.", other);
                "aarch64-linux-android29"
            }
        }
    } else {
        println!("cargo:warning=[raw-ndk-sys] WARNING: Non-Android target '{}-{}' detected (host build), falling back to aarch64-linux-android29 for binding generation.", target_arch, target_os);
        "aarch64-linux-android29"
    };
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
        // 5. 不生成依赖目标 ABI 布局的测试（宿主侧运行会失败，规格 D3 修正项）
        .layout_tests(false)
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

    // ------------------------------------------------------------------------
    // Step 6: 发射链接指令（仅 Android 目标，规格 D6）
    // ------------------------------------------------------------------------
    // 宿主侧构建（cargo test）不发射，避免 host 链接器找不到 Android 系统库
    if target_os == "android" {
        // triple → sysroot 库目录名映射（注意 armv7 triple 对应 arm-linux-androideabi 目录）
        let libdir = match target_arch.as_str() {
            "aarch64" => "aarch64-linux-android",
            "arm" => "arm-linux-androideabi",
            "x86" => "i686-linux-android",
            "x86_64" => "x86_64-linux-android",
            // 不受支持的架构在 Step 4 已回退至 aarch64 triple，库目录同步回退
            _ => "aarch64-linux-android",
        };

        let lib_search = sysroot.join("usr").join("lib").join(libdir).join("29");
        println!("cargo:rustc-link-search=native={}", lib_search.display());
        println!("[raw-ndk-sys] LOG: Link search path emitted: {}", lib_search.display());

        // ANativeWindow / AAssetManager / AHardwareBuffer / ANativeActivity / ASensor 等 → libandroid.so
        println!("cargo:rustc-link-lib=android");
        // __android_log_* → liblog.so
        println!("cargo:rustc-link-lib=log");
        // AndroidBitmap_* / AImageDecoder_* → libjnigraphics.so
        println!("cargo:rustc-link-lib=jnigraphics");
        // NdkMedia* / NdkImage* → libmediandk.so
        println!("cargo:rustc-link-lib=mediandk");
        // AAudio* → libaaudio.so
        println!("cargo:rustc-link-lib=aaudio");
        // AMidi* → libamidi.so
        println!("cargo:rustc-link-lib=amidi");
        // ACamera* → libcamera2ndk.so
        println!("cargo:rustc-link-lib=camera2ndk");
        // ANeuralNetworks* → libneuralnetworks.so
        println!("cargo:rustc-link-lib=neuralnetworks");
        println!("[raw-ndk-sys] LOG: Link libraries emitted: android, log, jnigraphics, mediandk, aaudio, amidi, camera2ndk, neuralnetworks");
    }
}
