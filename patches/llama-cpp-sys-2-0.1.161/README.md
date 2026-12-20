# llama-cpp-sys-2 0.1.161 registry patches

Canon for the local Cargo registry copy of `llama-cpp-sys-2 0.1.161`
(`$CARGO_HOME/registry/src/index.crates.io-*/llama-cpp-sys-2-0.1.161`).
Re-apply after every registry refresh of this crate version; CI does the same
(see `.github/workflows/ci.yml`, "Apply llama.cpp registry patches").

| File | What | Status 2026-12-12 |
|---|---|---|
| `build.rs.patch` | compile generated `common/build-info.cpp` into the wrapper archive; link `llama-common-base` for static builds | applied |
| `log.cpp.patch` | `common_log_main()` `std::call_once` -> function-local statics (crash under `-static-libstdc++`) | applied |
| `speculative.cpp.patch` | drop MTP-draft position warnings | **not re-applied** — MTP draft is out of scope (Qwen4 no-MTP law); warning-only change. Verified 2026-12-18: it neither applies nor reverse-applies against a pristine 0.1.161 registry copy (stale context) — regenerate before any future use; CI applies an explicit patch list and fails loudly on stale patches |
| `ggml-rpc/`, `ggml-rpc.h` | vendored `ggml-rpc` sources at proto-5.0.0 pin `f5b9bd39` | copy into `llama.cpp/ggml/src/ggml-rpc/` only when a `GGML_RPC=ON` build is claimed |

Apply a patch (idempotent, CRLF-safe):

```bash
cd "$CARGO_HOME/registry/src/index.crates.io-*/llama-cpp-sys-2-0.1.161"
tr -d '\r' < patches/llama-cpp-sys-2-0.1.161/build.rs.patch | patch -p1
```

If the hunk is already applied, `patch` reports "Reversed (or previously
applied)" and the CI loop skips it. Keep `build.rs.patch` and
`log.cpp.patch` applied before building llama.cpp on Windows-GNU.
