# Llama-RS — HANDOFF (new session)

## Банда T8 cargo-deny 0.22.3 2026-12-28 (Muse Linux, гілка `band/t8-cargo-deny` від master `169d2bb`)
- `deny.toml`: явно `advisories.unmaintained = "all"` + `advisories.unsound = "all"` з обґрунтуванням (cargo-deny 0.22.0 звузив дефолт `unmaintained` all→workspace і додав `unsound` з дефолтом workspace) і піном інструмента cargo-deny **0.22.3**. Політику не послаблено, `ignore` не додано (наявних ignore у файлі не було).
- xtask: gate друкує версію cargo-deny проти піна 0.22.3 (попереджає, не фейлить; відсутній cargo-deny — як раніше loud SKIP); контрактний тест `deny_toml_pins_advisory_scope_all` у xtask. Gate deny-крок як прийнято в проєкті: тільки licenses+bans обидва графи.
- Deny cargo-deny 0.22.3 до/після, обидва графи (`x86_64-pc-windows-gnu` + `x86_64-unknown-linux-gnu`): до — `advisories ok`, `licenses ok, bans ok`; після — `advisories ok` (0 unmaintained / 0 unsound / 0 vulnerability / 0 yanked), `licenses ok, bans ok`; лише наявні warnings (windows-gnu 7: 4 duplicate + 3 license-not-encountered; linux-gnu 5: 2 duplicate + 3 license-not-encountered). Явна політика нових знахідок не відкрила. `Cargo.lock` лишається gitignored — рішення власника без змін.
- Гейт Linux однією командою (override як у розділі нижче: `LIBCLANG_PATH=/usr/lib/llvm-23/lib CMAKE=/usr/bin/cmake`, порожні `BINDGEN_EXTRA_CLANG_ARGS`/`CMAKE_*_FLAGS*`, `RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu`, Rust 1.101.0): `cargo xtask gate` **PASS 1247.69s холодний / 2.05s теплий на фінальному дереві** — fmt PASS 0.17s · clippy `--all-targets -D warnings` PASS 619.60s (нових лінтів 1.101 не було) · тести **80 passed / 0 failed / 0 ignored** (xtask 6/6, новий контрактний ok) 625.19s · deny PASS 2.65s обидва графи, `cargo-deny 0.22.3 (pinned)` · ratio **99.51%** (rs 6479 + js/json 32). Windows/MSYS2 не перевірялось.
- Файли банди (4): `deny.toml`, `xtask/src/main.rs`, `SECURITY.md`, `docs/HANDOFF_NEW_SESSION.md`. Один коміт на `band/t8-cargo-deny`, snapshot-push у гілку і той самий snapshot у `master` (Muse сам, власник тільки промт+тап). Workflow файли не чіпались.
- Відкриті рішення власника без змін: обов'язковий API-ключ `llama_serve` / fail-closed edge signing key; чи обов'язкові API-ключі; sccache/nextest і `debug=1`; коміт `Cargo.lock`; RS27-5 не перевідкривати.

## Розбір CI-лінк-фейлу 2026-12-21 (SubQ Windows): застарілий build.rs.patch
- Симптом #80/#81: лінкування тестових бінів `llama_rs` падає з undefined `ggml_*`/`gguf_*` з об'єктів llama.cpp усередині `libllama_cpp_sys_2`. Крок патчів у CI проходить (`applied build.rs.patch`, `applied log.cpp.patch`, `applied fit_extra_null.patch`).
- **Корінь:** закомічений `patches/llama-cpp-sys-2-0.1.161/build.rs.patch` був старішим за локальний registry-copy: у ньому не було блоку rename `ggml*.a` → `libggml*.a`. Без цього `extract_lib_names` (шукає лише `lib*.a`) мовчки викидає ggml-архіви з лінк-списку → undefined символи. Локально гейт зелений, бо там registry-copy вже був патчений вручну новішою версією.
- **Перевірка:** pristine crate з `.crate` + кожен патч → порівняння з локальним registry-copy. `log.cpp.patch` і `fit_extra_null.patch` = MATCH; `build.rs.patch` = DIFFERS (бракувало ggml-rename хунка).
- **Фікс:** патч перегенеровано з pristine-бази (5 hunks), round-trip доведено: pristine + patch == локальний registry-copy. `cargo clean`-крок, доданий за першою (хибною) гіпотезою про stale target cache, відкочено. Чистий перебілд локально: gate PASS 724.83s (обидва каталоги на місці).
- Решта патчів (log.cpp, fit_extra_null) і сам механізм CI-патчів були в порядку.

## Локальний `loc_ratio` skip-list 2026-12-20 (SubQ Windows, MSYS2): vendor/ + llama.cpp-master/
- Фолоу-ап приймання: `xtask` `loc_ratio` тепер скіпає untracked/gitignored робочі копії `vendor` і `llama.cpp-master` (було лише `target/.git/.llvm/.cmake`), тож `cargo xtask gate` не залежить від стану боксу; трековані джерела рахуються як раніше. Додано юніт-тест `loc_ratio_skips_untracked_vendor_checkouts` (фікстура під `target/`: 100 Rust-рядків + 1000 JSON-рядків у `vendor/` і `llama.cpp-master/` → PASS лише зі skip-list; після тесту фікстура прибрана).
- Верифікація Windows (обидва каталоги на місці, нічого не переносилось): **`cargo xtask gate` PASS 46.58s** — fmt · clippy · test (xtask unit 5/5, новий тест ok) · deny ok/ok · ratio **99.50%** (rs 6430 + js/json 32).
- Пре-існуючий червоний CI (не від merge, окремо): llama-rs #79/#77 — windows job `Check (xtask)` падає на лінкуванні `llama-cpp-sys-2 0.1.161` (`ggml_abort`/`ggml_nbytes`/`ggml_backend_*` undefined у об'єктах `llama.cpp/src/**` при `cargo test` бінів). Локально не відтворено (гейт зелений); кандидат окремої банди — перевірити, чи CI-кеш `target` і патчі `build.rs.patch` дають змішаний стан.

## Приймання `linux-port` 2026-12-20 (SubQ Windows, MSYS2): MERGED
- `linux-port` (snapshot `8111803`: Muse 2026-12-18..20 — LAN API key/CORS opt-in, Cursor rules, deny.toml, SECURITY/README/SVG, vendored patch оновлення, OpenCode V2) → `master` merge `f3a682a` (`--no-ff`). `linux-port` видалено локально й на remote.
- Windows-гейт `cargo xtask gate`: **PASS** — холодна збірка clippy 476.58s + test-компіляція 480.89s; теплий прогін 37.50s: fmt 3.24s · clippy 6.57s · test 5.97s (**78 passed / 0 failed**: 43 lib + 11 edge + 4 serve + 4 main + 9 serve-bin + 6 integration + 1 doctest) · deny 21.66s обидва графи (windows-gnu + linux-gnu: `bans ok, licenses ok`; license-not-encountered/duplicate — warn за каноном) · ratio **99.50%** (rs 6401 + js/json 32).
- **Чесна примітка про перший FAIL:** перший прогін упав лише на `xtask` тесті `loc_ratio_counts_the_rust_share` (17.51% → 29.75%): локальний walk рахує pre-existing gitignored/untracked робочі дерева **`vendor/`** (від 2026-12-07, 203 MB) і **`llama.cpp-master/`** (обидва не в жодній гілці й не в Cargo.lock: lock пінить `llama-cpp-2 0.1.156` / `llama-cpp-sys-2 0.1.161`; walk пропускає лише `target/.git/.llvm/.cmake`). Гейт повторено з обома тимчасово перенесеними в `target/accept-local-backup` (потім повернуто на місце, обидва на диску). Код гілки не змінювався. Окрема банда (не ця): додати `vendor`/`llama.cpp-master` у skip-list `loc_ratio` або прибрати локальні копії.
- `.github/workflows/ci.yml` свідомо не входив у snapshot (GitHub App без workflows дозволу) — локальна зміна не доїхала; окремо власнику/App. RS27-5, `debug=1`, обов'язковий API-ключ — owner-рішення без змін.

## OpenCode V2 банда 2026-12-20 (Muse Linux, гілка linux-port)
- `opencode.json` V1→V2 за зразком LinFS/telenetis (тільки формат): `skills` тепер масив `["S:/rust/GSV/.agents/skills"]` замість `skills.paths`, MCP `gsv_mcp_openbot` переїхав під `mcp.servers`. Усі значення й Windows-шляхи дослівно без змін: `$schema`, `instructions` (`S:/rust/GSV/AGENTS.md`, `AGENTS.md`, `docs/HANDOFF_NEW_SESSION.md`), `type: local`, `command` (`S:/rust/GSV/target/live/gsv-mcp.exe --repo-root S:/rust/GSV`), `cwd: S:/rust/GSV`. JSON валідний (`python3 -m json.tool`).
- Гейт Linux (override: `LIBCLANG_PATH=/usr/lib/llvm-23/lib CMAKE=/usr/bin/cmake`, порожні `BINDGEN_EXTRA_CLANG_ARGS`/`CMAKE_*_FLAGS*`, `RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu`): `cargo xtask gate` PASS — fmt 0.24s, clippy `-D warnings` 1.13s, тести 78/0 (43+11+4+9+6+4+1 doctest), deny licenses+bans ok/ok обидва графи, ratio 99.50% (rs 6401 + js/json 32; +6 рядків JSON від розгорнутого V2), total 6.25s warm. Windows/MSYS2 не перевірялось — приймання SubQ: `git fetch && git checkout linux-port`, `unset RUSTUP_TOOLCHAIN`, `cargo xtask gate`, далі merge за критеріями нижче; окремо перевірити, що OpenCode на Windows підхоплює V2 (`skills` масивом, `mcp.servers.gsv_mcp_openbot`).
- Стан на старті банди: локальний `linux-port` 186d47a, remote `linux-port` 7a4e000, `master` 8fc0969, SubQ не мерджив. `.github/workflows/ci.yml` не чіпався і в snapshot-push не входить (нема дозволу `workflows` у GitHub App). `debug=1` не вмикався (owner decision, розділ нижче). RS27-5 не чіпався.

## Cursor rules банда 2026-12-19 (Muse Linux, гілка linux-port)
- Власні `.cursor/rules/*.mdc` (6, мінімум саме llama-rs, не копія GSV-кіта): `llama-rs-entry` (єдиний `alwaysApply: true` — plugin хаба, folder MCP `type: http`, handoff у тому ж коміті, одна банда/один коміт, owner gates), `msys2-windows-gnu` (globs toolchain/.cargo/Cargo.toml; MSYS2 UCRT64, pin плаває, профіль через `cygpath -u "$USERPROFILE"` — без хардкоду користувача, npm нема, Linux override), `rust-first-gate` (globs src/tests/benches/examples/xtask; гейт однією командою `cargo xtask gate`), `vendored-ggml-patches` (globs patches/build.rs/Cargo.toml/workflows; vendored ggml C++ чесно, exact pins парою, `build.rs.patch`+libclang, CI workflow не чіпати — локальна зміна не доїхала на remote без дозволу `workflows`), `llama-serve-security` (globs serve/edge/SECURITY; API key і CORS opt-in, обов'язковий ключ = owner decision), `git-band` (description-only; явний стейджинг, HEREDOC, без amend після push). `AGENTS.md` отримав вказівник на `.cursor/rules/`.
- Гейт Linux (override з розділу нижче): `cargo xtask gate` PASS — fmt 0.20s, clippy `-D warnings` 0.56s, тести 78/0, deny licenses+bans ok/ok, ratio 99.60% (rs 6401 + js/json 26), total 2.45s warm (перший прогін 46.96s). Windows/MSYS2 не перевірялось — приймання SubQ: `git fetch && git checkout linux-port`, `unset RUSTUP_TOOLCHAIN`, `cargo xtask gate`, далі merge за критеріями нижче. `.github/workflows/ci.yml` у цій банді не чіпався і в snapshot-push не входить.
- Стан гілок на старті банди: remote `linux-port` 567d3cd, `master` 8fc0969, SubQ не мерджив.

## LAN-банда 2026-12-18 (Muse Linux, ця гілка)
- `llama_serve`: opt-in `--api-key`/`LLAMA_API_KEY` (Bearer на все, крім `/health`/preflight, constant-time, 401); CORS `*` прибрано — тільки `--cors-origin <origin>`; LAN-bind без ключа = `SECURITY WARNING` у лог. Дефолт `0.0.0.0:8080` (band 233) без змін.
- Гейт Linux: fmt чисто, clippy `-D warnings` 0, тести 74/0, ratio ~99.59% (rs/(rs+js+json)); смоук: health 200, models без ключа 401, з ключем 200, CORS-заголовка нема. Linux-збірці треба `LIBCLANG_PATH=/usr/lib/llvm-23/lib CMAKE=/usr/bin/cmake` + порожні `BINDGEN_EXTRA_CLANG_ARGS`/`CMAKE_*_FLAGS*` (ambient wins над `.cargo/config.toml`).
- Власнику: ввімкнути ключ і роздати його GSV omni/клієнтам, або лишити trusted-LAN як є; обов'язковий ключ на LAN — owner-рішення.

## 🔴 ПРИЙМАННЯ 2026-12-18 — Muse (Linux) → SubQ (Windows S:/rust)

Власник скаже: **«продовжуй згідно планів»** — це і є інструкція прийняти цю гілку.
Автор роботи нижче: **Muse у Linux** (2026-12-18), Windows-збірка НЕ перевірялась — її перевіряє **SubQ під Windows**.

- **Гілка:** `linux-port` поверх `master`; пуш у GitHub заблокований, доки власник не вибере репозиторії для GitHub App (403 Resource not accessible by integration). Коли гілка з'явиться на remote — `git fetch origin && git checkout linux-port`.
- **Коміти Muse (від бази до HEAD, без цього handoff-коміту):**
  - `bb8373e` registry patches справді застосовуються, CI падає голосно на stale
  - `b9f1279` ed25519-dalek 2→3, curve25519 5.1.0 (RUSTSEC-2026-0620)
  - `d917b78` static mut heartbeat → AtomicU64
  - `c0c891b` README/SVG/SECURITY
- **Що зроблено:** патчі, які CI мовчки пропускав, тепер застосовуються і перевіряються; RUSTSEC закрито; мінус unsafe блок; README чесний про vendored ggml C++.
- **Гейт на Linux (Muse):** 73/0 тестів, clippy 0, ratio 99.58%, deny чисто.
- **Ризики саме Windows-збірки:** справжній тест build.rs.patch — Windows-збірка з libclang; обидві CI-гілки перевірено на Linux.
- **Наступні банди за планом:** llama_serve 0.0.0.0:8080 + CORS * без auth за дизайном (SECURITY.md); прибрати інструкцію токена в URL з DEVELOPMENT.md.

**Кроки приймання SubQ (MSYS2 bash, канон):**
```bash
export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"
unset RUSTUP_TOOLCHAIN  # rust-toolchain.toml пінить stable-x86_64-pc-windows-gnu; ${USER} в MSYS порожній
cd /s/rust/llama-rs
git fetch origin && git checkout linux-port && git status -sb
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
# ratio: канонічний loc-audit проєкту/GSV --stretch-96, де він є
git checkout master && git merge --no-ff linux-port
git push origin master && git branch -d linux-port && git push origin --delete linux-port
```

**Критерії готовності приймання:** MSYS2-гейт зелений на Windows, merge у базову гілку, гілку `linux-port` видалено локально й на remote, цей handoff оновлено одним рядком про merge (дата, merge-коміт). Якщо гейт червоний — не мерджити, зафіксувати першу помилку тут і окремою бандою фіксити; Windows-гілки коду не переписувати заради Linux.
**Не чіпати без власника:** RS27-5 рішення, owner-gate проєкти, секрети/`.env*`/`data/*`, `git add -A` заборонено.

---

Canon journal continues in [`HANDOFF.md`](./HANDOFF.md) — this file is the
kit-canon entry point (`gsv_products_scan` / GSV `rules-check` registry gate).

- **Root**: `S:/rust/llama-rs` (Cargo project = repo root).
- **Backend**: `llama-cpp-sys-2 0.1.161` + `llama-cpp-2 0.1.156` (ECO-8.2,
  2026-12-12; was 0.1.154; wrapper pin stays 0.1.156 + `fit_extra_null.patch`,
  see `Cargo.toml`) (vendored upstream; see
  [`LLAMA_UPDATE.md`](./LLAMA_UPDATE.md)); registry `build.rs` patches + one MTP
  `common/log.cpp` edit must survive registry re-extraction (canon:
  `patches/llama-cpp-sys-2-0.1.161/`).
- **State (2026-09-10)**: MTP Phase 4/5/6 green (`MtpSession`, `llama_speed --draft
  models/mtp-Qwen3.8-27B-Q8_0.gguf` exit 0); RAM preflight + `cpu_low_ram` preset
  landed (Phase 2 of [`PERFORMANCE_RESEARCH.md`](./PERFORMANCE_RESEARCH.md));
  heartbeat (`LLAMA_RS_HEARTBEAT=1` → `target/live/llama_heartbeat.json`) feeds GSV
  keep-live band 225.
- **Model**: `models/Qwen3.8-27B-UD-IQ2_XXS.gguf` (GDN hybrid, mmap-only on the
  7.4 GiB box). Bench numbers: [`BENCHMARKS.md`](./BENCHMARKS.md).
- **Tests**: `cargo fmt -- --check` → `cargo clippy --all-targets` → `cargo test`
  (or `cargo xtask check`); ratio via `cargo xtask loc`.
- **State (2026-09-13)**: `llama_serve` (OpenAI-compat `:8080`, hidden
  autostart via `cargo xtask serve-install`, `--log-file`, MinGW DLL staging)
  is UP with the 27B; GSV keep-live `llama_rs.alive=true`. Swarm path landed
  in Rust: `rpc` cargo feature + `src/safe/rpc.rs` (`--rpc host:port`,
  `/v1/models.rpc_workers`); GGML_RPC=ON links clean with vendored
  `ggml-rpc` sources at proto-5.0.0 pin `f5b9bd39` (6th registry addition).
  Plan: Pi 4 `ggml-rpc-server` at the same pin → A54 Termux (docs/DISTRIBUTED.md).
- **State (2026-09-14)**: ticket drain — chat-template safe API (`src/safe/chat.rs`,
  c450159) + crates.io prep (examples + `cargo package` clean, 57f558b). Board:
  bump `llama-cpp-2 -> 0.1.156` left **open** (re-apply 6 registry patches + full
  rebuild + serve downtime); swarm band stays blocked on Pi 4 / A54 hardware.
- **State (2026-10-16)**: owner decision moved the worker/APK role from Telenetis
  into the engines (`GSV_AGI_PATH.md` §worker/APK, commit `ae83e24`; `PRODUCTS.md`
  row `llama-rs` = provider id **`bunke-rock`**). `llama_edge` is now **hub-edge
  first**: `--hub-edge http://<lan>:9999/api/edge` routes register/join/poll through
  the GSV single-entry reverse proxy (fronts poolAI `/api/v1`), carrying
  `x-gsv-edge-token` from `GSV_EDGE_TOKEN` (`--edge-token-env`); the legacy direct
  `--coordinator …:8091` path is kept. Edge token is **never logged** (`Endpoint`
  masks it). `cargo xtask build-matrix [--build]` adds the exe/bin/apk matrix
  (win-gnu/msvc, linux x86_64/aarch64, android arm64) with SHA-256 for the
  already-built `llama_rs`/`llama_serve`/`llama_edge` artifacts; `--build` gates
  `cargo build --release --target` by `rustup target list --installed`, skipping
  absent cross linkers honestly. Gate: fmt + clippy `-D` 0 + `--lib --bin *`
  tests green (11 edge + 3 xtask); `--test integration` blocked only because the
  live debug `llama_edge`/`llama_serve` hold `target/debug/*.exe` (integration is
  lib-only, untouched). One local commit, **no push** (B11).

## Gate + build speed (2026-12-18, Muse Linux -> SubQ Windows)

- **One band command: `cargo xtask gate`** = fmt `--all -- --check` ->
  clippy `--all-targets -D warnings` -> `cargo test --workspace` ->
  cargo-deny licenses+bans (both graphs from deny.toml) -> local Rust
  ratio >= 96% (no sibling GSV build; `cargo xtask loc` stays the stretch
  audit). Fail-fast, per-step timings, nonzero exit on the first FAIL.
  A missing cargo-deny prints a loud `SKIP` and does not fail the gate
  (installing it is an owner decision); when present its verdict is hard.
- Linux proof (4 CPU, warm target): fmt 0.27s, clippy 17.06s, test 38.88s
  (78 tests), deny 4.57s (ok/ok both graphs), ratio 99.60% PASS,
  **total 60.79s**. On Linux the gate needs the ambient toolchain to win
  over the Windows defaults in `.cargo/config.toml` (no `force = true`,
  by design): `LIBCLANG_PATH=/usr/lib/llvm-23/lib CMAKE=/usr/bin/cmake
  RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu cargo xtask gate`.
  Without `LIBCLANG_PATH` bindgen fails in the clippy step - that is the
  known Linux-env gap, not a code failure. On the Windows box nothing
  changes: `unset RUSTUP_TOOLCHAIN`, toolchain pin wins.
- **Profile deliberately unchanged.** The measured win elsewhere is
  `[profile.dev/test] debug = 1` (rusty-engine, same day: clean test
  build -19%, target -25%; gsv-fruttyfly already ships it). Here it was
  NOT applied: a profile change re-fingerprints `llama-cpp-sys-2` and
  forces a one-time full CMake C++ rebuild, and that cost/benefit was
  not measured on this box (clean C++ build on weak hardware). Owner
  call: if applied, do it once, expect one long rebuild, then cheaper
  Rust links; measure `cargo xtask gate` before/after on Windows.
- **Do not enable without the owner** (installs on his machine):
  - `sccache` - incremental crates and bin/proc-macro crates are not
    cached; incremental is on here, so sccache would need
    `CARGO_INCREMENTAL=0`. It also does nothing for the CMake C++ side
    unless wired as a C/C++ compiler launcher too.
  - `cargo-nextest` - official benches 1.37-3.38x on test *run* time
    only (16 cores, build excluded); no doctests (separate
    `cargo test --doc`); slow process spawn on Windows. Warm test step
    here is 38.88s, mostly compile/link.
  - `mold` - ELF-only, no COFF, useless for windows-gnu; Linux x86_64
    rustc >= 1.90 already links with bundled rust-lld. The only
    windows-gnu candidate is MinGW lld, but swapping the linker under
    `-static-libstdc++` + DLL staging is an owner decision with a
    before/after link measurement, not a drive-by.
- `codegen-units`/`split-debuginfo`: leave defaults without a
  measurement; split-debuginfo is platform-specific and risks the
  windows-gnu DWARF setup. If linking OOMs, `CARGO_BUILD_JOBS=2` first.
