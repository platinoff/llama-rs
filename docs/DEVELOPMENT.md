# llama.rs Development Guide

Step-by-step guide for Rust developers: build, test, benchmarks, git.

## Prerequisites

- **Rust**: installed via [rustup](https://rustup.rs).
- **64-bit Windows target**:
  ```bash
  rustup default stable-x86_64-pc-windows-msvc
  ```
  Building the MSVC target requires **Build Tools for Visual Studio** with the **"Desktop development with C++"** workload (provides `link.exe`).
- **CMake**: the bundled llama.cpp is built via **CMake** (`llama-cpp-sys` build script). Install CMake ([download](https://cmake.org/download/) or `winget install Kitware.CMake`) and ensure `cmake` is on your `PATH` (restart the terminal after install).
- **Clang / libclang**: the `llama-cpp-2` dependency uses **bindgen** at build time and needs **libclang**. Either:
  - **Option A:** In Visual Studio Installer → Modify your Build Tools → **Individual components** → search **"Clang"** and install **"C++ Clang tools for Windows"** (or **"C++ Clang compiler for Windows"**), then ensure the Clang `bin` (containing `libclang.dll`) is on `PATH` or set `LIBCLANG_PATH` to that `bin` folder.
  - **Option B:** Install [LLVM](https://releases.llvm.org/) (Windows installer) and set `LIBCLANG_PATH` to the LLVM `bin` directory (e.g. `C:\Program Files\LLVM\bin`).
- **llama.cpp**: built automatically by the `llama-cpp-2` crate from its bundled source; no separate clone required.

## Build

**Canon (Windows GNU, always):** MSYS2 bash — never PowerShell, never bare
`cmd`. Bare `cargo run` fails (two binaries: `llama_rs`, `llama_speed`);
always name the binary. Hidden/logon launches have no ucrt64 on `PATH`, so
`llama_serve` needs the MinGW DLLs beside the exe (`cargo xtask
serve-install` stages them).

```bash
C:\msys64\usr\bin\bash.exe -lc 'export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"; export RUSTUP_TOOLCHAIN="stable-x86_64-pc-windows-gnu"; cd /s/rust/llama-rs && unset CARGO_TARGET_DIR && cargo run --bin llama_rs -- --help'
```

**Windows (MSVC):** Run the build from a **Developer Command Prompt** so that `link.exe` and the C++ toolchain are on `PATH`. Set `LIBCLANG_PATH` so bindgen finds libclang (e.g. after installing "C++ Clang tools for Windows"):

```powershell
$env:LIBCLANG_PATH = "C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Tools\Llvm\x64\bin"
cmd /c "`"C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\Common7\Tools\VsDevCmd.bat`" -arch=amd64 && cd /d s:\rust\llama-rs\llama-rs-project && cargo build --release"
```

Or open **"x64 Native Tools Command Prompt for VS 2026"** from the Start menu, then:

```cmd
set LIBCLANG_PATH=C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Tools\Llvm\x64\bin
cd /d s:\rust\llama-rs\llama-rs-project
cargo build --release
```

Plain build (if your shell already has the VS environment):

```bash
cd llama-rs-project
cargo build
```

Release (optimized 64-bit exe):

```bash
cargo build --release
```

Artifact: `target\release\llama_rs.exe`.

**Linux:** `.cargo/config.toml` `[env]` pins Windows paths
(`LIBCLANG_PATH=S:\rust\llama-rs\.llvm`, `CMAKE=…\cmake.exe`,
`BINDGEN_EXTRA_CLANG_ARGS` MSYS2 includes, `_WIN32_WINNT` CMake flags) with
no `force = true`, so ambient environment wins — but only if you actually
set it; otherwise bindgen fails with "Unable to find libclang". Override
every pinned variable (empty counts as set) and apply the registry patches
first (same list as CI; a patch that neither applies nor reverse-applies
is stale — fix it, do not skip it):

```bash
export RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu
export CMAKE=/usr/bin/cmake
export LIBCLANG_PATH=/usr/lib/llvm-23/lib   # dir holding libclang.so.*
export BINDGEN_EXTRA_CLANG_ARGS= CMAKE_C_FLAGS= CMAKE_CXX_FLAGS=
export CMAKE_C_FLAGS_RELEASE= CMAKE_CXX_FLAGS_RELEASE=
cargo fmt -- --check && cargo clippy --all-targets && cargo test
```

Needs system `cmake`, a C++ compiler and `libclang` (no sudo installs in
the ecosystem Linux pass — use what the box already has).

## Tests

```bash
cargo test
```

- Unit tests in `src/lib.rs`.
- Integration tests in `tests/`.

## Benchmarks (ultra-speed)

```bash
cargo bench
```

Benchmarks are defined in `benches/`. After integrating with llama.cpp you can add metrics such as tokens/sec and time to first token.

## Git and first commit

1. Initialize (if not already done):
   ```bash
   cd llama-rs-project
   git init
   ```

2. Stage and create the first commit:
   ```bash
   git add .
   git commit -m "hello llama rust"
   ```

3. Remote repository and push (with gittoken):
   - Create a repo on GitHub/GitLab etc.
   - Add remote:
     ```bash
     git remote add origin https://github.com/YOUR_USER/llama-rs-project.git
     ```
   - Use a **Personal Access Token** (gittoken) instead of a password. Example with token in URL:
     ```bash
     git remote set-url origin https://YOUR_TOKEN@github.com/YOUR_USER/llama-rs-project.git
     git push -u origin master
     ```
     Or enter the token as the password when running `git push` if using a credential manager.
   - If your default branch is `main`: run `git branch -M main` then `git push -u origin main`.

## Useful commands (pure Rust, no shell/YAML)

| Action      | Command                 | xtask |
|------------|-------------------------|-------|
| Build      | `cargo build --release` | `cargo xtask check` = fmt --check + clippy + test |
| Test       | `cargo test`            | `cargo xtask test` |
| Benchmarks | `cargo bench`           | — |
| Check      | `cargo check`          | `cargo xtask clippy` |
| Lint       | `cargo clippy`          | `cargo xtask clippy` |
| Format     | `cargo fmt`             | `cargo xtask fmt` |
| Ratio      | `cargo run --manifest-path S:/rust/GSV/Cargo.toml --bin gsv-loc-audit -- --repo-root S:/rust/llama-rs --stretch-96` | `cargo xtask loc` (99.46% now) |
| Sizing     | `docs/SIZING.md`        | `cargo xtask sizing` |

`cargo xtask` is pure Rust (`xtask/src/main.rs`, no Python/Java) — replaces shell where logical, keeps ratio ≥96%. MSYS2 bash only for `cargo`/`git`.

See [BENCHMARKS.md](BENCHMARKS.md) for speed benchmarks and inference metrics.

## API usage example

```rust
use llama_rs::{Backend, Model, Context, GenerateOptions, ModelParams, ContextParams, generate, generate_stream};
use std::path::Path;

let backend = Backend::init()?;
let model = Model::load_from_file(&backend, Path::new("model.gguf"), &ModelParams::default())?;
let mut context = model.new_context(&backend, ContextParams::default())?;

// One-shot generation with builder
let opts = GenerateOptions::builder().max_tokens(64).temperature(0.7).build();
let out = generate(&model, &mut context, "Hello", &opts)?;

// Stop when output ends with any of these strings
let opts = GenerateOptions::builder()
    .stop_sequence("\n\n")
    .stop_sequence("Human:")
    .build();

// Streaming: callback per decoded piece
let opts = GenerateOptions::builder().max_tokens(32).build();
let full = generate_stream(&model, &mut context, "Hi", &opts, |chunk| print!("{}", chunk))?;
```

See [PLAN.md](PLAN.md), [ARCHITECTURE.md](ARCHITECTURE.md), [CONCEPT.md](CONCEPT.md), [SIZING.md](SIZING.md).

## Optional: embeddings feature

To get a vector representation of text (for RAG, similarity, etc.):

```toml
[dependencies]
llama_rs = { path = ".", features = ["embeddings"] }
```

```rust
use llama_rs::{Backend, Model, Context, ModelParams, ContextParams, embed};

let backend = Backend::init()?;
let model = Model::load_from_file(&backend, Path::new("model.gguf"), &ModelParams::default())?;
let mut context = model.new_context(&backend, ContextParams::default())?;
let vec = embed(&model, &mut context, "Your text here")?;
// vec.len() == model.n_vocab() (logits size)
```
