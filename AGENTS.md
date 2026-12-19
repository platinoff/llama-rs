# AGENTS.md — llama-rs (plugin)

This tree is a **portable plugin** of the rust-folder environment (`S:/rust`).
**Global rules first:** `S:/rust/GSV/AGENTS.md` · `S:/rust/GSV/docs/gsv/GSV_AGI_PATH.md`.
Open `S:/rust/GSV/gsv.code-workspace` (GSV first) so hub MCP, tickets, bands, and sprints stay wired. Do **not** copy the VDT kit here. Do **not** install User-scope Cursor MCP.

When a multi-agent workflow pattern is more relevant in PoolAI than here, copy the **idea** from `S:/rust/poolAI` — not PoolAI product files.

Local canon: [`docs/HANDOFF_NEW_SESSION.md`](docs/HANDOFF_NEW_SESSION.md) · [`docs/ROADMAP.md`](docs/ROADMAP.md). Cursor rules: [`.cursor/rules/`](.cursor/rules/) (one `alwaysApply` entry; the rest load by globs/description). Tests: `cargo xtask gate` (fmt `--check` → clippy `-D warnings` → `cargo test --workspace` → cargo-deny licenses+bans both graphs → local ratio ≥96%; timed, fail-fast). Let `rust-toolchain.toml` win (`unset RUSTUP_TOOLCHAIN`).
