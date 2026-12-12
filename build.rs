//! Link shim history.
//!
//! The 0.1.154-era build linked the pristine `llama-cpp-sys-2` archive, which
//! does not pull `llama-common-base` (the static lib carrying the generated
//! `build-info.cpp`: `llama_commit`, `llama_build_number`, ...). This crate
//! whole-archived that archive so the final Rust link resolved.
//!
//! Since ECO-8.2 the CI applies the repo registry patches
//! (`.github/workflows/ci.yml`) and the patched `llama-cpp-sys-2` build script
//! links `llama-common-base` itself, so the shim is gone: whole-archiving it a
//! second time duplicated the `build-info.cpp` symbols at link time.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
}
