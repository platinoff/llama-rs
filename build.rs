//! Link shim for the windows-gnu CI build.
//!
//! The upstream `llama-cpp-sys-2` 0.1.154 archive does not link
//! `llama-common-base`, the static lib carrying the generated
//! `build-info.cpp` (`llama_commit`, `llama_build_number`, ...). The local
//! registry copy is patched for this (see `patches/`), but CI builds the
//! pristine crate, so the final Rust link fails with undefined references.
//!
//! Emitting the missing archive here is enough: the sys build script already
//! exports its `OUT_DIR` as a link search path, and this crate's link args come
//! after the dependency libs. Guarded to windows-gnu + the static build.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let target = std::env::var("TARGET").unwrap_or_default();
    if target == "x86_64-pc-windows-gnu" {
        // whole-archive: rustc places a crate's own native libs before the
        // dependency libs, so a plain `-l` would be searched before
        // llama-common introduces its references. Whole-archive includes the
        // definitions unconditionally (the archive holds only build-info.o).
        println!("cargo:rustc-link-lib=static:+whole-archive=llama-common-base");
    }
}
