<p align="center">
  <img src="docs/assets/hero.svg" alt="llama.rs — Llama inference orchestrated in Rust: staged GGUF load, safe API, native llama.cpp compute" width="100%">
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-yellow.svg" alt="MIT"></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/rust-99.58%25-orange?logo=rust" alt="Rust 99.58%"></a>
  <a href="https://github.com/sponsors/platinoff"><img src="https://img.shields.io/badge/sponsor-GitHub-ea4aaa?logo=github-sponsors" alt="Sponsor"></a>
</p>

# llama.rs · Llama in Rust

**llama.rs** is a **Rust-native** implementation of Llama inference: the API,
orchestration and control flow are Rust (`src/safe/` — tokenize → decode →
sample → accept), and only the heavy math runs in the linked
[llama.cpp](https://github.com/ggml-org/llama.cpp) backend via the
`llama-cpp-2` crate. Honest accounting: product code is **99.58% Rust** by
the ecosystem ratio audit (`cargo xtask loc`, `.rs` vs `.rs`+`.js`/`.json`);
the repo also carries vendored ggml-rpc C++ sources under `patches/` for
optional distributed builds, and the backend itself is native code.

Three binaries ship from one crate:

| Binary | What it does |
|---|---|
| `llama_rs` | CLI: staged disk→RAM GGUF load (mmap/mlock, progress), one-shot generation, GSV heartbeat |
| `llama_serve` | OpenAI-compatible HTTP server (`/v1/models`, `/v1/chat/completions`, SSE streaming) on `:8080` |
| `llama_edge` | poolAI edge worker: register/heartbeat/poll via the GSV hub edge, ed25519-signed capability document |

Plus `llama_speed` behind the `metrics` feature. Cargo features:
`embeddings`, `metrics`, `rpc` (ggml RPC workers), `vulkan` (GPU offload).

## Quick start

**Prerequisites.** Stable Rust; CMake; a C++ compiler; and **libclang**
(bindgen needs it — without it the build fails with
`Unable to find libclang`). The canonical host is Windows with the GNU
toolchain (`stable-x86_64-pc-windows-gnu`, pinned in `rust-toolchain.toml`)
under MSYS2 bash; Linux works with the overrides below.

**Registry patches (do not skip).** `llama-cpp-2` is exact-pinned
(`=0.1.156`, with `llama-cpp-sys-2 =0.1.161`) because the local Cargo
registry copies carry patches documented in `patches/`:
`llama-cpp-sys-2-0.1.161/build.rs.patch` + `log.cpp.patch` and
`llama-cpp-2-0.1.156/fit_extra_null.patch`. CI applies exactly that list
and **fails loudly** if a patch neither applies nor reverse-applies — a
stale patch is a bug to fix, not to skip. Re-apply after every registry
refresh of those crate versions; bumping either pin means re-applying all
patches onto the fresh registry copy. `speculative.cpp.patch` is
intentionally not applied (MTP draft out of scope).

**Windows (canon, MSYS2 bash):**

```bash
export RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnu
# LIBCLANG_PATH / CMAKE defaults for the owner's box live in .cargo/config.toml
cargo build --release
./target/release/llama_rs.exe --help
./target/release/llama_rs.exe path/to/model.gguf "Your prompt"
```

**Linux:**

```bash
export RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu
export CMAKE=/usr/bin/cmake
export LIBCLANG_PATH=/usr/lib/llvm-23/lib   # dir holding libclang.so.*
# .cargo/config.toml pins Windows paths without force=true: ambient env wins,
# but every pinned variable must be overridden (empty counts as set)
export BINDGEN_EXTRA_CLANG_ARGS= CMAKE_C_FLAGS= CMAKE_CXX_FLAGS=
export CMAKE_C_FLAGS_RELEASE= CMAKE_CXX_FLAGS_RELEASE=
cargo fmt -- --check && cargo clippy --all-targets && cargo test
cargo run --bin llama_rs -- path/to/model.gguf "Your prompt"
```

**Serve and edge:**

```bash
# OpenAI-compatible server (no model = /v1/models smoke mode, chat 503)
cargo run --bin llama_serve -- models/model.gguf --port 8080
curl http://127.0.0.1:8080/v1/models

# Edge worker via the GSV hub single-entry proxy (token from env, never logged)
GSV_EDGE_TOKEN=... cargo run --bin llama_edge -- \
  --hub-edge http://<lan>:9999/api/edge --worker-id edge-01 \
  --rpc-endpoint <lan>:50052
```

⚠️ `llama_serve` binds `0.0.0.0:8080` by default; auth is opt-in
(`--api-key <key>` / `LLAMA_API_KEY` → `Authorization: Bearer <key>` on
everything except `/health`) and CORS is off unless
`--cors-origin <origin>` is passed. A LAN bind without a key warns loudly
at startup. The LAN default is a deliberate trusted-LAN choice so GSV peers can
reach it. Pass `--host 127.0.0.1` for local-only use and never expose the
port beyond a trusted LAN without an authenticating proxy. See
[SECURITY.md](SECURITY.md).

**Checks:** `cargo xtask check` (fmt + clippy + test), `cargo xtask loc`
(ratio ≥96% gate), `cargo bench` (criterion, `benches/speed.rs`).

## Architecture

<p align="center">
  <img src="docs/assets/architecture.svg" alt="Architecture: llama_rs CLI, llama_serve and llama_edge over the safe Rust API (Backend, Model, Context, generate), llama.cpp backend via llama-cpp-2, GSV hub and optional ggml RPC workers" width="100%">
</p>

| Path | Description |
|---|---|
| `src/lib.rs` | Public API re-exports |
| `src/safe/` | Backend, Model (staged load), Context, generate/stream, embed, chat, preflight, rpc, mtp |
| `src/bin/` | `llama_serve`, `llama_edge`, `llama_speed` (metrics) |
| `src/main.rs` | `llama_rs` CLI + GSV heartbeat/progress reporting |
| `src/net.rs`, `src/log.rs`, `src/metrics.rs`, `src/error.rs` | LAN address resolution, rolling log sink, inference metrics, errors |
| `patches/` | Registry patches for the pinned llama-cpp crates (+ vendored ggml-rpc sources) |
| `xtask/` | Pure-Rust task runner: check, loc, sizing, build matrix, installers |
| `docs/` | Architecture, development, distributed inference, sizing, roadmap |
| `tests/`, `benches/`, `examples/` | Integration tests, criterion benches, chat/generate/staged examples |

`unsafe` is confined to two audited sites: a lifetime transmute for the
synchronous staged-load progress callback (`src/safe/staged.rs`) and the
feature-gated ggml RPC FFI declaration (`src/safe/rpc.rs`). Everything
else, including all three binaries, is safe Rust; FFI proper lives in the
`llama-cpp-2` dependency.

## Status

Version 0.1.0, MIT, edition 2021. Working today: staged GGUF loading with
progress + GSV live reporting, CLI generation, OpenAI-compatible serving
with streaming, embeddings/metrics features, ed25519-signed edge worker
(`ed25519-dalek 3`, upgraded for RUSTSEC-2026-0620), optional Vulkan
offload and ggml RPC distributed inference (LAN-only, plaintext upstream
transport). Gate on Linux: fmt clean, clippy 0 warnings, 73 tests passed /
0 failed, ratio 99.58%. The canonical Windows GNU gate runs on the owner's
box; see `docs/HANDOFF.md` and `docs/ROADMAP.md`.

## Security

See [SECURITY.md](SECURITY.md): threat model, the 2026-12 audit, and known
limitations (unauthenticated LAN server by design, known dev-default edge
signing key, untrusted-GGUF parsing in native code, registry-patch supply
chain).

## Relation to GSV

llama.rs is the inference satellite of
[GSV (Galaxy StarWalker Vision)](https://github.com/platinoff/GSV):
`llama_serve` is the live upstream behind the GSV OmniRouter hub,
`llama_rs` reports staged-load progress and heartbeats to GSV keep-live,
and `llama_edge` joins the poolAI coordinator through the GSV hub edge
proxy instead of dialing it directly. Global ecosystem rules live in the
GSV repo; this tree copies no VDT kit.

## Documentation

- [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) — build, test, benchmark, libclang/CMake details
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — architecture and module layout
- [docs/DISTRIBUTED.md](docs/DISTRIBUTED.md) — ggml RPC workers, edge topology
- [docs/SIZING.md](docs/SIZING.md) — n_ctx / n_batch and memory
- [docs/BENCHMARKS.md](docs/BENCHMARKS.md) — benchmarks and metrics
- [docs/ROADMAP.md](docs/ROADMAP.md) · [docs/HANDOFF.md](docs/HANDOFF.md)

## ❤️ Support / Donate

llama.rs is MIT and maintained in the open. If the tool saves you a session, here is how to keep it independent — pick whatever fits.

<p align="center">
  <a href="https://github.com/platinoff/llama-rs/stargazers"><img src="https://img.shields.io/badge/⭐_Star_the_repo-black?style=for-the-badge" alt="Star"></a>
  <a href="https://github.com/sponsors/platinoff"><img src="https://img.shields.io/badge/GitHub_Sponsors-ea4aaa?style=for-the-badge&logo=github-sponsors&logoColor=white" alt="GitHub Sponsors"></a>
</p>

| | |
|---|---|
| ⭐ **Star** | Free, and it actually helps people find the repo |
| 🐙 **[GitHub Sponsors](https://github.com/sponsors/platinoff)** | One-off or monthly · [github.com/sponsors/platinoff](https://github.com/sponsors/platinoff) |
| 💰 **Solana (SOL)** | `GcdgNtdE8NEk3z9sQ5jXv2tqguZjSYqPqNAtjsjPNJx8` |
| 🐛 **Issues** | Bugs and ideas: [github.com/platinoff/llama-rs/issues](https://github.com/platinoff/llama-rs/issues) |

## License

MIT — see [LICENSE](LICENSE).
