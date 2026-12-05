# CONTRIBUTING — Lint Arwaky

## Contribution Overview

Contribute to Lint Arwaky by keeping 7-layer architecture discipline, no-bypass fixes, and test-first changes. "Ready to merge" means: all local gates pass (format, clippy, self-lint, test suite), one regression test per FR, conventional commit, and a PR description that names the contribution path and links the issue.

## Contribution Guidelines

- **7-layer architecture**: every file belongs to a layer, named `layer_concern_role`, and obeys the layer's dependency rules. Read [ARCHITECTURE.md](ARCHITECTURE.md) before placing a new file.
- **Worktree discipline**: a feature or fix branch is worked in a git worktree, never by switching branches in the main checkout.
- **No async runtime in the core**: the linter core uses `std::thread` and `rayon`; `tokio` is confined to `file-watch` and `mcp-server`.
- **No bypasses**: `#[allow]`, `// eslint-disable`, and `# noqa` are not acceptable fixes. Correct the cause instead.
- **Single source of truth**: `crates/shared/template/` holds the document templates; `crates/shared/build.rs` embeds them into the binary at build time. Regenerate and commit with any template change.
- **Installer helper tests**: `scripts/tests/installer_lib_test.sh` is a pure-bash offline suite for the `scripts/lib.sh` installer helpers (no network, no sudo, no root, no bats). It runs inside `bash scripts/gates.sh` (Phase 1, alongside the format check) and can be run standalone with `bash scripts/tests/installer_lib_test.sh`.

## Workflow

| Step | Action                              | Detail                                                                                 |
|------|------------------------------------|----------------------------------------------------------------------------------------|
| 1    | Fork / Branch                     | `<prefix>-<scope>` branch cut from `main`; keep it short-lived and open a PR        |
| 2    | Implement                         | Follow FRD spec, write tests first in `crates/<crate>/tests/` named after the FR ID  |
| 3    | Self-review                       | Check the requirement's `Acceptance Criteria` in `PRD.md` and run `bash scripts/gates.sh` |
| 4    | Submit PR                         | Link the `BACKLOG` ID, describe what changed, name the contribution path              |
| 5    | Review                            | QA/PE sign-off on CRITICAL/WARNING findings, CI green, no merge conflicts            |
| 6    | Merge                             | Squash-merge the PR into `main` and delete the branch                               |

## Commit Convention

| Type     | Usage                                  | Example                                 |
|----------|----------------------------------------|------------------------------------------|
| `feat`   | New feature or capability              | `feat(auth): add login endpoint`        |
| `fix`    | Bug fix                                 | `fix(auth): handle expired token`       |
| `docs`   | Documentation only                     | `docs(frd): update FR-AUTH-001`        |
| `test`   | Adding/updating tests                 | `test(auth): add edge case for timeout` |
| `refactor` | Code refactor, no behaviour change  | `refactor(auth): extract middleware`    |
| `chore`  | Maintenance, deps, config             | `chore: bump dependencies`             |

## Reference

| Artifact | Purpose                                        | Link|
|----------|------------------------------------------------|------|
| PRD      | Business goals, user stories, and scope        | [PRD.md](PRD.md)|
| Architecture | System boundaries, tech stack, and infra   | [ARCHITECTURE.md](ARCHITECTURE.md)|

### Status

> What IS true now, with dates and evidence. The sections above state how contributions are accepted; this records the current state of the contribution infrastructure.

- Last reconciled: 2026-12-06. Document templates live in `crates/shared/template/` and are embedded into the binary at build time by `crates/shared/build.rs` (whose `resolve_assets` walk-up is bounded to the workspace root); a template change must regenerate and commit the embedded copy.
- The installer helper test `scripts/tests/installer_lib_test.sh` is a pure-bash offline suite and runs inside `bash scripts/gates.sh` (Phase 1, alongside the format check).
