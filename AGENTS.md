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
│   ├── lib.rs                           # root binary crate 
│   ├── root_cli_main_entry.rs           # CLI entry 
│   ├── root_entry_container.rs          # DI wiring 
│   ├── root_mcp_main_entry.rs           # MCP entry 
│   ├── root_tui_main_entry.rs           # TUI entry
│   ├── auto-fix/                        # auto-fix engine 
│   ├── cli-commands/                    # CLI command handlers
│   ├── config-system/                   # config parsing + workspace detection 
│   ├── dispatcher/                      # command dispatch + panic isolation 
│   ├── doc-rules/                       # doc-shape + line-drift checks (AE6xx) 
│   ├── external-lint/                   # shells out to clippy/ruff/eslint/mypy
│   ├── file-watch/                      # watch mode 
│   ├── filesystem/                      # filesystem scanning 
│   ├── git-hooks/                       # pre-commit / pre-push hook integration 
│   ├── import-rules/                    # layer & import boundary (AES2xx) 
│   ├── logging/                         # structured logging 
│   ├── maintenance/                     # codebase maintenance checks 
│   ├── mcp-server/                      # MCP protocol adapter (surface) 
│   ├── naming-rules/                    # naming rule checks (AES1xx) 
│   ├── orphan-rules/                    # orphan detection (AES5xx) 
│   ├── project-setup/                   # scaffold / init 
│   ├── quality-rules/                   # file & content quality (AES3xx) 
│   ├── report-formatter/                # violation report formatting 
│   ├── role-rules/                      # role/layer enforcement (AES4xx) 
│   ├── shared/                          # shared folder 
│   ├── structure-rules/                 # folder structure (AES7xx) 
│   └── tui/                             # terminal UI 
├── workspaces-bad/                      # scanner fixtures: intentional AES violations
├── workspaces-good/                     # scanner fixtures: clean AES-conformant code
├── scripts/                             # release, install, gates, podman helpers
└── AGENTS.md                            # this file
```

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

### Status

> What IS true now, with dates and evidence. The sections above state how agents SHOULD work here; this records the current toolchain and gate state.

- Last reconciled: 2026-12-05. Toolchain is `stable` (rustc 1.100.1 observed on the build host); the workspace `Cargo.toml` sets `edition = "2024"`.
- `.github/workflows/ci.yml` carries the merge-blocking jobs: `clippy` (`cargo clippy --all-targets -- -D warnings`), `fmt` (`cargo fmt --all -- --check`), `test` (`cargo nextest run --workspace --lib --tests`), and `lint` (AES Self-Lint via `lint-arwaky-cli check .`, the only self-lint check that blocks merges).
