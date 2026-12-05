# ROADMAP — Lint Arwaky

## Progress Overview

This roadmap tracks Lint Arwaky's feature deliveries in priority order: P0 infrastructure (config-system, filesystem) first, then P1 architectural-rule capabilities (import-rules, doc-rules, naming-rules, orphan-rules), then P2 rule and surface capabilities, then P3 maintenance and interactive surfaces. Each PR item below carries its Priority, State, and a Backlog link to the owning crate's `BACKLOG.md`, which is the single source for that feature's progress evidence.

## Roadmap Status

### PR-LA-001: auto-fix

| Aspect       | Detail                            |
|--------------|----------------------------------|
| Priority     | P2                                |
| State        | Done                              |
| Backlog      | [BACKLOG.md](crates/auto-fix/BACKLOG.md) |

### PR-LA-002: cli-commands

| Aspect       | Detail                              |
|--------------|-------------------------------------|
| Priority     | P2                                    |
| State        | Done                                  |
| Backlog      | [BACKLOG.md](crates/cli-commands/BACKLOG.md) |

### PR-LA-003: config-system

| Aspect       | Detail                              |
|--------------|-------------------------------------|
| Priority     | P0                                    |
| State        | Done                                  |
| Backlog      | [BACKLOG.md](crates/config-system/BACKLOG.md) |

### PR-LA-004: dispatcher

| Aspect       | Detail                              |
|--------------|-------------------------------------|
| Priority     | P2                                    |
| State        | Done                                  |
| Backlog      | [BACKLOG.md](crates/dispatcher/BACKLOG.md) |

### PR-LA-005: doc-rules

| Aspect       | Detail                              |
|--------------|-------------------------------------|
| Priority     | P1                                    |
| State        | Done                                  |
| Backlog      | [BACKLOG.md](crates/doc-rules/BACKLOG.md) |

### PR-LA-012: maintenance

| Aspect       | Detail                              |
|--------------|-------------------------------------|
| Priority     | P3                                    |
| State        | Done                                  |
| Backlog      | [BACKLOG.md](crates/maintenance/BACKLOG.md) |

### PR-LA-006: external-lint

| Aspect       | Detail                              |
|--------------|-------------------------------------|
| Priority     | P2                                    |
| State        | Done                                  |
| Backlog      | [BACKLOG.md](crates/external-lint/BACKLOG.md) |

### PR-LA-007: file-watch

| Aspect       | Detail                              |
|--------------|-------------------------------------|
| Priority     | P3                                    |
| State        | Done                                  |
| Backlog      | [BACKLOG.md](crates/file-watch/BACKLOG.md) |

### PR-LA-008: filesystem

| Aspect       | Detail                              |
|--------------|-------------------------------------|
| Priority     | P0                                    |
| State        | Done                                  |
| Backlog      | [BACKLOG.md](crates/filesystem/BACKLOG.md) |

### PR-LA-009: git-hooks

| Aspect       | Detail                              |
|--------------|-------------------------------------|
| Priority     | P3                                    |
| State        | Done                                  |
| Backlog      | [BACKLOG.md](crates/git-hooks/BACKLOG.md) |

### PR-LA-010: import-rules

| Aspect       | Detail                              |
|--------------|-------------------------------------|
| Priority     | P1                                    |
| State        | Done                                  |
| Backlog      | [BACKLOG.md](crates/import-rules/BACKLOG.md) |

### PR-LA-013: mcp-server

| Aspect       | Detail                              |
|--------------|-------------------------------------|
| Priority     | P3                                    |
| State        | Done                                  |
| Backlog      | [BACKLOG.md](crates/mcp-server/BACKLOG.md) |

### PR-LA-011: logging

| Aspect       | Detail                              |
|--------------|-------------------------------------|
| Priority     | P2                                    |
| State        | Done                                  |
| Backlog      | [BACKLOG.md](crates/logging/BACKLOG.md) |

### PR-LA-014: naming-rules

| Aspect       | Detail                              |
|--------------|-------------------------------------|
| Priority     | P1                                    |
| State        | Done                                  |
| Backlog      | [BACKLOG.md](crates/naming-rules/BACKLOG.md) |

### PR-LA-015: orphan-rules

| Aspect       | Detail                              |
|--------------|-------------------------------------|
| Priority     | P1                                    |
| State        | Done                                  |
| Backlog      | [BACKLOG.md](crates/orphan-rules/BACKLOG.md) |

### PR-LA-016: project-setup

| Aspect       | Detail                              |
|--------------|-------------------------------------|
| Priority     | P2                                    |
| State        | Done                                  |
| Backlog      | [BACKLOG.md](crates/project-setup/BACKLOG.md) |

### PR-LA-017: quality-rules

| Aspect       | Detail                              |
|--------------|-------------------------------------|
| Priority     | P2                                    |
| State        | Done                                  |
| Backlog      | [BACKLOG.md](crates/quality-rules/BACKLOG.md) |

### PR-LA-018: report-formatter

| Aspect       | Detail                              |
|--------------|-------------------------------------|
| Priority     | P2                                    |
| State        | Done                                  |
| Backlog      | [BACKLOG.md](crates/report-formatter/BACKLOG.md) |

### PR-LA-019: role-rules

| Aspect       | Detail                              |
|--------------|-------------------------------------|
| Priority     | P2                                    |
| State        | Done                                  |
| Backlog      | [BACKLOG.md](crates/role-rules/BACKLOG.md) |

### PR-LA-020: structure-rules

| Aspect       | Detail                              |
|--------------|-------------------------------------|
| Priority     | P2                                    |
| State        | Done                                  |
| Backlog      | [BACKLOG.md](crates/structure-rules/BACKLOG.md) |

### PR-LA-021: tui

| Aspect       | Detail                              |
|--------------|-------------------------------------|
| Priority     | P2                                    |
| State        | Done                                  |
| Backlog      | [BACKLOG.md](crates/tui/BACKLOG.md) |

## Reference

| Artifact     | Purpose                                          | Link|
|--------------|--------------------------------------------------|------|
| PRD          | Business goals, user stories, and scope          | [PRD.md](PRD.md)|
| Architecture | System boundaries, tech stack, and infra         | [ARCHITECTURE.md](ARCHITECTURE.md)|

### Status

> What IS true now, with dates and evidence. The main body above states what the roadmap SHOULD do; this section records current state and moves to the issue tracker as it changes.

- Last reconciled: 2026-12-06. `VERSION` and `Cargo.toml` are at 3.18.8 (verified against the checked-out tree); the v3.18.x line supersedes the earlier v3.16.x release declarations recorded in prior revisions of this file.
- All 21 PR items are State `Done`, with per-crate evidence in each crate's `BACKLOG.md` (gate: `CARGO_INCREMENTAL=0 cargo nextest run --workspace --lib --tests` → Tests job green; per-row Done citations carry the CI run + commit evidence).
- Release sign-off is recorded in `DEPLOY.md`; persona acceptance in `TEST.md` Section 4. Open audit findings are read from the issue tracker rather than restated here. The former "Audit Remediation (v3.7.1)" milestone is retired — every issue filed against it is closed.
