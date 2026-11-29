// PURPOSE: Default constants — single source of truth for ignore patterns and exceptions
// Used by: filesystem (build_file_index), config_system (ignored_paths), rule crates (exceptions)

/// Default directories to always ignore during filesystem scanning.
/// These are universal across all languages and project types.
/// `tests` and `benches` remain here so AES101/AES102 (production source
/// naming/suffix policy) never fire on test-suite files — AES103 is the rule
/// that owns `tests/`+`benches/` per ARCHITECTURE.md, and AES301's "every
/// scanned source file" intent is expressed through the config-merge path.
/// Config-specified ignored_paths are merged ON TOP of these defaults.
pub const DEFAULT_IGNORED_PATHS: &[&str] = &[
    ".git",
    "node_modules",
    "tests",
    "benches",
    "target",
    "dist",
    "build",
    "coverage",
    ".venv",
    "__pycache__",
    ".mypy_cache",
    ".ruff_cache",
];

/// Hard cap on total file content bytes retained in the warm file index.
/// Protects against unbounded memory growth when a scan discovers an
/// abnormal number of files (e.g. through symlinked outside trees).
pub const FILE_INDEX_CONTENT_CAP_BYTES: usize = 256 * 1024 * 1024;

/// Default file exceptions for rule checkers (naming, import, quality, orphan).
/// These files are barrel/entry-point files that should NOT be checked by rules.
/// Config exceptions are merged ON TOP of these defaults.
///
/// Note: main.rs, main.py, main.ts are NOT included — they should get violations
/// so they can be renamed to root_*_entry format per AES naming convention.
pub const DEFAULT_RULE_EXCEPTIONS: &[&str] = &[
    "lib.rs",
    "mod.rs",
    "build.rs",
    "__init__.py",
    "index.js",
    "index.ts",
    "index.tsx",
];
