---
trigger: always
description: "Lint Arwaky operational guide."
---
# AGENTS — Lint Arwaky

## Agent Overview

AI agents working in this workspace must know the AES 7-layer naming convention, the pinned Rust edition 2024 toolchain, and the exact CI gates before generating code, docs, or suggestions. ARCHITECTURE.md wins on ambiguity.

## Runtime

| Aspect          | Detail                                      |
| --------------- | ------------------------------------------- |
| Language        | Rust edition 2024 via rust-toolchain.toml   |
| Environment     | cargo workspace under crates/               |
| Artifacts       | target/ and $HOME/.local/bin/               |
| Package Manager | cargo, with Cargo.lock                      |
| Version Probe   | `rustc --version`                           |
| Setup           | `CARGO_INCREMENTAL=0 cargo build --release` |
| Activation      | None                                        |

## Project Structure

**Target layout (post-migration):** One flat crate per feature — every crate's `src/` co-locates all layers (`agent_*`, `capabilities_*`, `contract_*`, `taxonomy_*`, `utility_*`, `root_*`, `lib.rs`); no per-feature sub-crates under `crates/shared/`. Common member layout: `src/`, `benches/`, `tests/`, `Cargo.toml`, `BACKLOG.md` + `FRD.md` (feature/surface rule crates) or `DESIGN.md` (surface crates) or `DATA.md` (the `shared` folder). The crate rows below show only the level tag `[L<n>]` and any per-crate doc deviations.

```text
.
├── crates/
│   ├── lib.rs                           # root binary crate composition root
│   ├── root_cli_main_entry.rs           # CLI entry (root_* composition file)
│   ├── root_entry_container.rs          # DI wiring root (root_* composition file)
│   ├── root_mcp_main_entry.rs           # MCP entry (root_* composition file)
│   ├── root_tui_main_entry.rs           # TUI entry (root_* composition file)
│   ├── auto-fix/                        # auto-fix engine (bypass, symbol rename, unused import) [L2]
│   ├── cli-commands/                    # CLI command handlers (surface) [L3, surface, DESIGN.md]
│   ├── config-system/                   # config parsing + workspace detection [L0]
│   ├── dispatcher/                      # command dispatch + panic isolation (surface) [L3, surface, DESIGN.md]
│   ├── doc-rules/                       # doc-shape + line-drift checks (AES6xx) [L1]
│   ├── external-lint/                   # shells out to clippy/ruff/eslint/mypy [L1, AGENTS.md, ARCHITECTURE.md, CONTRIBUTING.md, PRD.md, README.md, ROADMAP.md]
│   ├── file-watch/                      # watch mode (notify-based) [L2]
│   ├── filesystem/                      # filesystem scanning / repo discovery [L0]
│   ├── git-hooks/                       # pre-commit / pre-push hook integration [L2]
│   ├── import-rules/                    # layer & import boundary (AES2xx) [L1]
│   ├── logging/                         # structured logging [L2]
│   ├── maintenance/                     # codebase maintenance checks [L2]
│   ├── mcp-server/                      # MCP protocol adapter (surface) [L3, surface, DESIGN.md]
│   ├── naming-rules/                    # naming rule checks (AES1xx) [L1]
│   ├── orphan-rules/                    # orphan detection (AES5xx) [L1]
│   ├── project-setup/                   # scaffold / init [L2]
│   ├── quality-rules/                   # file & content quality (AES3xx) [L1]
│   ├── report-formatter/                # violation report formatting [L2]
│   ├── role-rules/                      # role/layer enforcement (AES4xx) [L1]
│   ├── shared/                          # shared folder [L0, DATA.md]
│   ├── structure-rules/                 # folder structure (AES7xx) [L1]
│   └── tui/                             # terminal UI (surface) [L3, surface, DESIGN.md]
├── workspaces-bad/                      # scanner fixtures: intentional AES violations
├── workspaces-good/                     # scanner fixtures: clean AES-conformant code
├── scripts/                             # release, install, gates, podman helpers
└── AGENTS.md                            # this file
```

### Where Things Live

| Question | Answer |
| -------- | ------ |
| CLI / TUI / MCP entry points | `crates/root_cli_main_entry.rs`, `crates/root_tui_main_entry.rs`, `crates/root_mcp_main_entry.rs` |
| DI wiring (composition root) | `crates/root_entry_container.rs` (wired from `crates/lib.rs`) |
| AES-group → crate mapping | AES1xx → `naming-rules`, AES2xx → `import-rules`, AES3xx → `quality-rules`, AES4xx → `role-rules`, AES5xx → `orphan-rules`, AES6xx → `doc-rules`, AES7xx → `structure-rules` |
| Intentional-violation scanner fixtures | `workspaces-bad/` |
| Clean AES-conformant fixtures | `workspaces-good/` |
| Shared cross-feature types (VOs, macros) | `crates/shared/src/` (leaf shared folder; will become `package shared-lint-arwaky`, `lib shared` after the flat-crate migration) |

## Commands

| Category    | Command                                                                | Scope    | CI Gate           |
| ----------- | ---------------------------------------------------------------------- | -------- | ----------------- |
| Test (all)  | `CARGO_INCREMENTAL=0 cargo nextest run --workspace --lib --tests -j 2` | All      | ci.yml: Tests     |
| Test (unit) | `CARGO_INCREMENTAL=0 cargo nextest run -p <crate>`                     | One unit | ci.yml: Tests     |
| Test (file) | `CARGO_INCREMENTAL=0 cargo nextest run -p <crate> --test <file>`       | One file | ci.yml: Tests     |
| Lint        | `CARGO_INCREMENTAL=0 cargo fmt --all -- --check`                       | All      | ci.yml: Format    |
| Type Check  | `CARGO_INCREMENTAL=0 cargo clippy --all-targets -- -D warnings`        | All      | ci.yml: Clippy    |
| Arch Scan   | `lint-arwaky-cli check .`                                              | All      | ci.yml: Self-Lint |

## Reference

| Artifact     | Purpose                                    | Link                               |
| ------------ | ------------------------------------------ | ---------------------------------- |
| README       | What the tool does, every command, install | [README.md](README.md)             |
| CONTRIBUTING | Branch, commit, and PR conventions         | [CONTRIBUTING.md](CONTRIBUTING.md) |
| ARCHITECTURE | Layer contract for every crate             | [ARCHITECTURE.md](ARCHITECTURE.md) |
| ROADMAP      | What ships next, in order                  | [ROADMAP.md](ROADMAP.md)           |
| PRD          | What the product does and why              | [PRD.md](PRD.md)                   |
