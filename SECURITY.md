# Security — llama.rs

## Threat model

llama.rs runs local GGUF inference for the GSV ecosystem on a trusted LAN.
Its network surfaces are explicit and deliberately simple; treat anything
beyond the trusted LAN as hostile.

- **`llama_serve` is LAN-first, auth opt-in.** It binds `0.0.0.0:8080`
  by default (owner decision, so GSV/VM/edge peers reach it by LAN
  address) and speaks plaintext HTTP. Since the 2026-12-18 LAN band:
  `--api-key <key>` / `LLAMA_API_KEY` requires
  `Authorization: Bearer <key>` on every route except `/health` and CORS
  preflight (constant-time compare); CORS headers are **off** unless
  `--cors-origin <origin>` is passed (`*` restores the old permissive
  behaviour and warns); a non-loopback bind without a key logs a loud
  `SECURITY WARNING` at startup. Without a key, anyone who can reach the
  port can still spend your GPU/CPU on inference. Mitigations in code:
  header/body size caps (1 MiB / 8 MiB, `413` beyond), 30s read timeout,
  single inference at a time. Operator duties: set an API key (and give
  it to GSV omni / clients) or pass `--host 127.0.0.1` for local-only
  use; never port-forward or proxy it to an untrusted network without an
  authenticating, TLS-terminating proxy in front.
- **`llama_edge` carries credentials.** The GSV edge token comes from the
  environment (`GSV_EDGE_TOKEN` by default), is sent as
  `x-gsv-edge-token`, and is never logged (masked to last-4 in
  diagnostics). The capability document is ed25519-signed
  (`ed25519-dalek 3`). **Known limitation:** if
  `LLAMA_EDGE_SIGNING_KEY` / `--signing-key` is unset, a publicly known
  dev-default key is used so LAN tests match poolAI's dev verifier —
  anyone can forge such a document. Set a real key for anything beyond
  LAN tests; making the default fail-closed is an owner decision.
  Transport is plaintext HTTP to the hub/coordinator: trusted LAN only.
  Prefer the env var over `--signing-key` (argv is visible locally).
- **GGUF files are untrusted input to native code.** Model parsing happens
  in llama.cpp (C++), including mmap/mlock paths. Only load models from
  sources you trust; a malicious GGUF is a native-code parser exploit
  surface that safe Rust around it cannot remove.
- **ggml RPC (`rpc` feature) is plaintext and proof-of-concept upstream.**
  Workers (`ggml-rpc-server`) must stay on the LAN; model weights and KV
  cache cross that transport unencrypted.
- **GSV live reporting** (`GSV_LIVE=1`) POSTs staged-load progress to the
  hub over plaintext HTTP and writes a heartbeat JSON (pid, model path,
  version) under `target/live/` or `LLAMA_HEARTBEAT_PATH`. Opt-in via env.

## Audit 2026-12-18

Scope: crate + binaries + xtask, tracked files, local git history
(shallow clone — full upstream history was not available to this audit),
dependency advisories.

- **Dependencies:** `cargo deny check advisories` — **ok** (no RUSTSEC
  advisories, no yanked crates). `ed25519-dalek 3.0.0` /
  `curve25519-dalek 5.1.0` already carry the RUSTSEC-2026-0620 fix
  (`b9f1279`). `bans`/`sources` ok; there is no `deny.toml`, so
  `licenses` fails against the default empty allowlist by construction —
  adding one is recommended so full `cargo deny check` can gate CI.
  `cargo audit` was not installed on the audit box; deny covers the same
  RUSTSEC data. Note `Cargo.lock` is gitignored here, so transitive
  versions float between machines — the two llama-cpp pins are exact
  (`=0.1.156` / `=0.1.161`) for that reason; consider committing the
  lockfile for reproducible, auditable builds.
- **Secrets scan:** no tokens, keys or passwords in tracked files or the
  available history. `*.pem`/`*.key`/`.env*` are gitignored. One
  documentation hazard: `docs/DEVELOPMENT.md` still shows putting a
  GitHub token in a remote URL — do not do that (URLs leak into shell
  history, `git remote -v` output and logs); use a credential manager.
- **Fixed in this audit** (`d917b78`): `llama_edge` kept heartbeat state
  in a `static mut` behind `unsafe`; replaced with `AtomicU64`.
- **`unsafe` remaining:** two sites — the staged-load progress-callback
  lifetime transmute (`src/safe/staged.rs`, sound while the load stays
  synchronous; documented at the site) and the feature-gated ggml RPC FFI
  (`src/safe/rpc.rs`, null-checked). The old README claim of "no unsafe"
  was wrong and has been corrected.
- **`unwrap`/`expect` in production code:** 3 sites (CLI arg already
  checked, staged-load internals); the rest are in tests/benches.
- **Supply chain:** builds depend on patches applied to the local Cargo
  registry copies of the pinned llama-cpp crates (`patches/`). CI applies
  an explicit list and fails loudly on stale patches. Anyone building
  outside CI must apply the same list — an unpatched registry copy is a
  different (and on Windows-GNU, broken) build. Vendored ggml-rpc C++
  sources under `patches/` are only copied in for `GGML_RPC=ON` builds.

## T8 cargo-deny pin (2026-12-28)

- Tool pinned to cargo-deny **0.22.3** in `deny.toml`;
  `advisories.unmaintained = "all"` and `advisories.unsound = "all"` are
  now explicit, because 0.22.0 narrowed the `unmaintained` default
  `all` → `workspace` and added `unsound` defaulting to `workspace` (an
  empty `[advisories]` would silently stop reporting transitive
  findings). Measured with cargo-deny 0.22.3 on both graphs
  (`x86_64-pc-windows-gnu`, `x86_64-unknown-linux-gnu`) before and after
  the pin: `advisories ok` both times — 0 unmaintained, 0 unsound,
  0 vulnerability, 0 yanked; `licenses ok, bans ok` both times (only the
  pre-existing duplicate / license-not-encountered warnings: 7 on
  windows-gnu, 5 on linux-gnu). No `ignore` entries added, policy not
  weakened. The gate deny step still keys on licenses/bans only; it now
  prints the installed cargo-deny version against the 0.22.3 pin
  (warn-only on mismatch), and the xtask contract test
  `deny_toml_pins_advisory_scope_all` pins the scope in `deny.toml`.
  `Cargo.lock` remains gitignored (owner decision, see Audit above), so
  transitive versions can float between machines.

## Recommendations

1. Owner decision: fail-closed edge signing key (refuse the dev default
   outside an explicit `--dev` flag). (`llama_serve` token option landed
   2026-12-18: `--api-key`/`LLAMA_API_KEY`; making it mandatory on LAN
   binds stays an owner decision.)
2. Add `deny.toml` (license allowlist) + `cargo deny check` in CI;
   consider committing `Cargo.lock`.
3. Scrub the token-in-URL instructions from `docs/DEVELOPMENT.md`.
4. Keep models, RPC workers and `:8080` on the trusted LAN; treat GGUF
   provenance like executable provenance.

## Reporting

Personal-ecosystem project (MIT, no support SLA). Report via the GitHub
issue tracker; never include tokens, signing keys or model files.

**T3 update — 2026-12-29:** `.config/nextest.toml` pins
`nextest-version = "0.9.150"`, the security floor for cargo-nextest
(RUSTSEC-2026-0412 / GHSA-vc25-qg58-w57c: 0.9.125..=0.9.149 allow
arbitrary code execution via a malicious portable recording under the
experimental record feature; fixed in 0.9.150). Older nextest refuses
to run in this repo (exit 92). The floor only moves up. sccache, if
used, must be 0.23.0+ (GHSA-cq5h-xgh7-v798 / GHSA-gr75-9mh4-3p26,
sccache-dist path traversal, fixed in 0.23.0; dist not enabled before
upgrade); sccache is not installed or configured by this repo.
