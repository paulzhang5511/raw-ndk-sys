#[cfg(feature = "regenerate")]
use std::collections::HashMap;
use std::env;
#[cfg(feature = "regenerate")]
use std::fs;
use std::path::Path;
#[cfg(feature = "regenerate")]
use std::path::PathBuf;

// ============================================================================
// Doxygen comment extraction — injects NDK Doxygen /** */ docs as #[doc]
// ============================================================================
// clang on Windows discards Doxygen /** */ comments from system headers during
// preprocessing, so bindgen's generate_comments(true) produces no #[doc] attrs.
// This module parses NDK C headers directly, extracts /** */ blocks, maps them
// to symbol names, and injects #[doc = "..."] into the generated bindings.rs.
// Only compiled when the `regenerate` feature is active.

#[cfg(feature = "regenerate")]
fn clean_doxygen_comment(raw: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        let stripped = trimmed
            .strip_prefix("* ")
            .or_else(|| trimmed.strip_prefix("*"))
            .unwrap_or(trimmed)
            .trim();
        let no_link = stripped.replace("{@link ", "").replace('}', "");
        let cleaned = remove_doxygen_tags(&no_link);
        let cleaned = cleaned.trim().to_string();
        if !cleaned.is_empty() {
            parts.push(cleaned);
        }
    }
    parts.join(" ")
}

#[cfg(feature = "regenerate")]
fn remove_doxygen_tags(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '@' {
            i += 1;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            if i < chars.len() && chars[i] == ' ' {
                i += 1;
            }
        } else {
            result.push(chars[i]);
            i += 1;
        }
    }
    result
}

#[cfg(feature = "regenerate")]
fn extract_symbol_name(decl: &str) -> Option<String> {
    let decl = decl.trim();
    let keywords = [
        "if", "for", "switch", "while", "return", "sizeof", "typedef",
    ];

    // Function: find WORD( where WORD starts with uppercase
    let mut search_pos = 0;
    while let Some(paren_pos) = decl[search_pos..].find('(') {
        let abs_pos = search_pos + paren_pos;
        let before = &decl[..abs_pos];
        let word_end = before.trim_end().len();
        if word_end == 0 {
            search_pos = abs_pos + 1;
            continue;
        }
        let mut word_start = word_end;
        while word_start > 0 {
            let c = before.as_bytes()[word_start - 1];
            if c.is_ascii_alphanumeric() || c == b'_' {
                word_start -= 1;
            } else {
                break;
            }
        }
        if word_start < word_end {
            let word = &before[word_start..word_end];
            if !keywords.contains(&word) && word.starts_with(|c: char| c.is_ascii_uppercase()) {
                return Some(word.to_string());
            }
        }
        search_pos = abs_pos + 1;
    }

    // Typedef
    if decl.starts_with("typedef") {
        if let Some(semi) = decl.rfind(';') {
            let before_semi = decl[..semi].trim();
            let words: Vec<&str> = before_semi.split_whitespace().collect();
            if let Some(last) = words.last() {
                let last = last.trim_end_matches('{');
                if !last.is_empty() {
                    return Some(last.to_string());
                }
            }
        }
    }

    // Struct
    if decl.starts_with("struct") {
        let rest = decl.strip_prefix("struct").unwrap_or(decl).trim();
        if let Some(brace) = rest.find('{') {
            let name = rest[..brace].trim();
            if !name.is_empty() {
                return Some(name.to_string());
            }
        }
    }

    // Enum value
    let trimmed = decl.trim_end_matches(|c: char| c == ',' || c == ';' || c.is_ascii_whitespace());
    if let Some(eq_pos) = trimmed.find('=') {
        let name = trimmed[..eq_pos].trim();
        if !name.is_empty() && name.chars().next().map(|c| c.is_ascii_alphabetic()).unwrap_or(false) {
            return Some(name.to_string());
        }
    }

    None
}

#[cfg(feature = "regenerate")]
fn extract_doxygen_blocks(filepath: &Path) -> HashMap<String, String> {
    let content = match fs::read_to_string(filepath) {
        Ok(c) => c,
        Err(_) => return HashMap::new(),
    };

    let mut result = HashMap::new();
    let bytes = content.as_bytes();
    let len = bytes.len();
    let mut i = 0;

    while i < len {
        if i + 2 < len && bytes[i] == b'/' && bytes[i + 1] == b'*' && bytes[i + 2] == b'*' {
            let comment_start = i + 3;
            let mut j = comment_start;
            while j + 1 < len {
                if bytes[j] == b'*' && bytes[j + 1] == b'/' {
                    break;
                }
                j += 1;
            }
            if j + 1 >= len {
                break;
            }
            let comment_raw = &content[comment_start..j];
            i = j + 2;

            while i < len && (bytes[i] == b'\n' || bytes[i] == b'\r' || bytes[i] == b' ' || bytes[i] == b'\t') {
                i += 1;
            }

            let decl_start = i;
            while i < len && bytes[i] != b';' && bytes[i] != b'{' && bytes[i] != b'\n' {
                i += 1;
            }
            if i < len && (bytes[i] == b';' || bytes[i] == b'{') {
                i += 1;
            }
            let decl_raw = &content[decl_start..i];

            let decl_trimmed = decl_raw.trim();
            if decl_trimmed.is_empty() || decl_trimmed.starts_with("//") || decl_trimmed.starts_with("/*") {
                continue;
            }

            let comment = clean_doxygen_comment(comment_raw);
            if comment.is_empty() {
                continue;
            }

            if let Some(sym) = extract_symbol_name(decl_trimmed) {
                result.entry(sym).or_insert(comment);
            }
        } else {
            i += 1;
        }
    }

    result
}

#[cfg(feature = "regenerate")]
fn scan_headers(include_dirs: &[PathBuf]) -> HashMap<String, String> {
    let mut doc_map = HashMap::new();
    for dir in include_dirs {
        if !dir.exists() {
            continue;
        }
        let mut stack = vec![dir.clone()];
        while let Some(current) = stack.pop() {
            let entries = match fs::read_dir(&current) {
                Ok(e) => e,
                Err(_) => continue,
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().map(|e| e == "h").unwrap_or(false) {
                    let partial = extract_doxygen_blocks(&path);
                    for (sym, doc) in partial {
                        doc_map.entry(sym).or_insert(doc);
                    }
                }
            }
        }
    }
    doc_map
}

#[cfg(feature = "regenerate")]
fn inject_docs(bindings_path: &Path, doc_map: &HashMap<String, String>) -> usize {
    let content = match fs::read_to_string(bindings_path) {
        Ok(c) => c,
        Err(_) => return 0,
    };

    let lines: Vec<&str> = content.lines().collect();
    let mut output = String::with_capacity(content.len() + doc_map.len() * 200);
    let mut injected = 0;

    for line in &lines {
        let trimmed = line.trim_start();

        let sym = None
            .or_else(|| {
                trimmed.strip_prefix("pub fn ").and_then(|s| {
                    s.split(|c: char| !c.is_alphanumeric() && c != '_').next()
                })
            })
            .or_else(|| {
                trimmed.strip_prefix("pub struct ").and_then(|s| {
                    s.split(|c: char| !c.is_alphanumeric() && c != '_').next()
                })
            })
            .or_else(|| {
                trimmed.strip_prefix("pub const ").and_then(|s| {
                    s.split(|c: char| !c.is_alphanumeric() && c != '_').next()
                })
            })
            .or_else(|| {
                trimmed.strip_prefix("pub type ").and_then(|s| {
                    s.split(|c: char| !c.is_alphanumeric() && c != '_').next()
                })
            });

        if let Some(sym) = sym {
            if let Some(doc) = doc_map.get(sym) {
                let already_doced = output.lines().last()
                    .map(|l| l.trim().starts_with("#[doc"))
                    .unwrap_or(false);

                if !already_doced {
                    let indent = &line[..line.len() - trimmed.len()];
                    let escaped = doc.replace('\\', "\\\\").replace('"', "\\\"");
                    output.push_str(indent);
                    output.push_str("#[doc = \"");
                    output.push_str(&escaped);
                    output.push_str("\"]\n");
                    injected += 1;
                }
            }
        }

        output.push_str(line);
        output.push('\n');
    }

    if injected > 0 {
        let _ = fs::write(bindings_path, output);
    }
    injected
}

// ============================================================================
// Main build script
// ============================================================================

fn main() {
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();

    // ------------------------------------------------------------------------
    // Link directives — always emitted for Android targets (spec D6)
    // ------------------------------------------------------------------------
    if target_os == "android" {
        let ndk_home = env::var("ANDROID_NDK_HOME")
            .or_else(|_| env::var("NDK_HOME"))
            .unwrap_or_default();

        if !ndk_home.is_empty() {
            let host_tag = if cfg!(target_os = "macos") {
                "darwin-x86_64"
            } else if cfg!(target_os = "windows") {
                "windows-x86_64"
            } else {
                "linux-x86_64"
            };

            let sysroot = Path::new(&ndk_home)
                .join("toolchains")
                .join("llvm")
                .join("prebuilt")
                .join(host_tag)
                .join("sysroot");

            if sysroot.exists() {
                let libdir = match target_arch.as_str() {
                    "aarch64" => "aarch64-linux-android",
                    "arm" => "arm-linux-androideabi",
                    "x86" => "i686-linux-android",
                    "x86_64" => "x86_64-linux-android",
                    _ => "aarch64-linux-android",
                };

                let lib_search = sysroot.join("usr").join("lib").join(libdir).join("29");
                println!("cargo:rustc-link-search=native={}", lib_search.display());
            }
        }

        println!("cargo:rustc-link-lib=android");
        println!("cargo:rustc-link-lib=log");
        println!("cargo:rustc-link-lib=jnigraphics");
        println!("cargo:rustc-link-lib=mediandk");
        println!("cargo:rustc-link-lib=aaudio");
        println!("cargo:rustc-link-lib=amidi");
        println!("cargo:rustc-link-lib=camera2ndk");
        println!("cargo:rustc-link-lib=neuralnetworks");
    }

    // ------------------------------------------------------------------------
    // Binding regeneration — only when `regenerate` feature is active
    // ------------------------------------------------------------------------
    // By default the crate ships pre-generated `src/bindings.rs` (with injected
    // Doxygen docs). Regeneration requires ANDROID_NDK_HOME + libclang.
    #[cfg(feature = "regenerate")]
    {
        println!("cargo:warning=[raw-ndk-sys] Regenerate feature active — generating bindings from NDK headers...");

        let ndk_home = env::var("ANDROID_NDK_HOME").unwrap_or_else(|_| {
            panic!("ANDROID_NDK_HOME is required when the `regenerate` feature is enabled.");
        });

        let host_tag = if cfg!(target_os = "macos") {
            "darwin-x86_64"
        } else if cfg!(target_os = "windows") {
            "windows-x86_64"
        } else {
            "linux-x86_64"
        };

        let sysroot = Path::new(&ndk_home)
            .join("toolchains")
            .join("llvm")
            .join("prebuilt")
            .join(host_tag)
            .join("sysroot");

        if !sysroot.exists() {
            panic!("NDK Sysroot missing at: {}", sysroot.display());
        }

        println!("cargo:rerun-if-changed=wrapper.h");
        println!("cargo:rerun-if-changed=build.rs");
        println!("cargo:rerun-if-env-changed=ANDROID_NDK_HOME");

        let target_triple = if target_os == "android" {
            match target_arch.as_str() {
                "aarch64" => "aarch64-linux-android29",
                "arm" => "armv7-linux-androideabi29",
                "x86" => "i686-linux-android29",
                "x86_64" => "x86_64-linux-android29",
                _ => "aarch64-linux-android29",
            }
        } else {
            "aarch64-linux-android29"
        };

        let usr_include = sysroot.join("usr").join("include");
        let arch_include = usr_include.join(&target_arch);

        let bindings = bindgen::Builder::default()
            .header("wrapper.h")
            .clang_arg(format!("-I{}", usr_include.display()))
            .clang_arg(format!("-I{}", arch_include.display()))
            .clang_arg("-target")
            .clang_arg(target_triple)
            .clang_arg("-fparse-all-comments")
            .generate_comments(true)
            .derive_default(true)
            .layout_tests(false)
            .generate()
            .expect("bindgen generation failed.");

        let out_dir = env::var("OUT_DIR").expect("Cargo OUT_DIR not defined.");
        let out_path = PathBuf::from(&out_dir).join("bindings.rs");

        bindings.write_to_file(&out_path).expect("Failed to write bindings.rs.");

        // Inject Doxygen comments from NDK headers
        let doc_map = scan_headers(&[usr_include.clone(), arch_include.clone()]);
        let injected = inject_docs(&out_path, &doc_map);
        println!("cargo:warning=[raw-ndk-sys] Injected {} doc comments.", injected);
    }

    // When regenerate is not active, no build-time generation occurs.
    // The crate uses the shipped src/bindings.rs directly.
}
