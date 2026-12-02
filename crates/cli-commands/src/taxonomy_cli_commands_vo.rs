// PURPOSE: CLI value objects — clap-based Cli/Commands, transport endpoints/URLs,
//          command catalog, and lint-result aliases.
use clap::{Parser, Subcommand, ValueEnum};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::taxonomy_action_vo::ActionName;
use shared::taxonomy_format_vo::Format;
use shared::taxonomy_message_vo::DescriptionVO;
use shared::taxonomy_message_vo::Suggestion;

// ─── Cli and Commands (from taxonomy_cli_vo) ──────────────────────────

#[derive(Parser, Debug)]
#[command(name = "lint-arwaky")]
#[command(about = "Lint Arwaky CLI: Autonomous Code Quality Gatekeeper.", long_about = None)]
#[command(version = shared::RELEASE_VERSION)]
pub struct Cli {
    /// Show debug information
    #[arg(short, long, global = true)]
    pub verbose: bool,

    /// Minimize output
    #[arg(short, long, global = true)]
    pub quiet: bool,

    /// Directory to save output reports (overrides config)
    #[arg(short, long, global = true)]
    pub output_dir: Option<String>,

    /// Filter output by AES rule code (e.g. AES101, AES102, AES301, AES303)
    #[arg(long, alias = "filter", global = true)]
    pub rules: Option<String>,

    #[command(subcommand)]
    pub command: Commands,
}

/// Linter groups selectable via `--group` on `scan` / `check`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ValueEnum)]
pub enum ScanGroup {
    /// Run every linter (default when `--group` is omitted).
    All,
    /// Quality rules (AES301–AES305).
    Quality,
    /// Role rules (AES401–AES406).
    Role,
    /// Import rules (AES201–AES205).
    Import,
    /// Naming rules (AES101–AES103).
    Naming,
    /// Orphan detection.
    Orphan,
    /// External linters (ruff, eslint, clippy, …).
    External,
    /// Doc invariants (AES601–AES607).
    Doc,
    /// Folder layout (AES701–AES706).
    Structure,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Run all linters and calculate score.
    #[command(alias = "check")]
    Scan {
        /// Path to scan
        path: Option<String>,
        /// Scan only a specific workspace member by name (e.g. "shared", "import-rules")
        #[arg(long)]
        member: Option<String>,
        /// Output format: text, json, sarif, junit
        #[arg(long, default_value_t = Format::Text)]
        format: Format,
        /// Run only a specific linter group; omit for all linters.
        #[arg(long, value_enum)]
        group: Option<ScanGroup>,
    },

    /// Apply safe automatic fixes
    Fix {
        /// Path to fix
        path: Option<String>,
        /// Preview changes without applying them
        #[arg(long)]
        dry_run: bool,
    },

    /// CI mode (exit 1 if score < threshold)
    Ci {
        /// Path to lint
        path: Option<String>,
        /// Minimum quality score to pass
        #[arg(long, default_value_t = 80)]
        threshold: u32,
    },

    /// Diagnose environment health
    Doctor,

    /// Scan for security vulnerabilities
    Security {
        /// Path to scan
        path: Option<String>,
    },

    /// Scan for library vulnerabilities
    Dependencies {
        /// Path to scan
        path: Option<String>,
    },

    /// Watch and lint on changes
    Watch {
        /// Path to watch
        path: Option<String>,
    },

    /// Run AES analysis on git-changed files
    GitDiff {
        /// Git base branch to diff against
        #[arg(long, default_value = "HEAD")]
        base: String,
        /// Path to scan
        path: Option<String>,
        /// Filter changed files by name
        #[arg(long)]
        filter: Option<String>,
    },

    /// Install git pre-commit hook
    InstallHook,

    /// Remove git pre-commit hook
    UninstallHook,

    /// Show version
    Version,

    /// List active linters/adapters
    Adapters,

    /// Create default config
    Init,

    /// Install linter adapter dependencies
    Install {
        /// Use sudo for npm global install
        #[arg(long)]
        sudo: bool,
    },

    /// Print MCP server config for clients
    McpConfig {
        /// Client type (claude, hermes, vscode, all)
        #[arg(long, default_value = "all")]
        client: String,
    },

    /// Show active configuration
    ConfigShow,
}

// ─── Transport / protocol VOs — now live in `shared::taxonomy_transport_vo` ─
pub use shared::TransportEndpoint;
pub use shared::TransportProtocol;
pub use shared::TransportUrlVO;

// ─── Command catalog (from taxonomy_command_catalog_vo) ───────────────

/// Mirrors the CLI binary subcommands in crates/root_cli_main_entry.rs (Command enum).
pub static COMMAND_CATALOG: &[(&str, &str, &str)] = &[
    (
        "check",
        "Run full architecture compliance analysis",
        "lint-arwaky-cli check /path",
    ),
    (
        "scan",
        "Deep directory scan (alias for check)",
        "lint-arwaky-cli scan ./src/",
    ),
    ("fix", "Apply safe fixes", "lint-arwaky-cli fix file.py"),
    (
        "ci",
        "CI-optimized with exit codes",
        "lint-arwaky-cli ci /path --threshold 80",
    ),
    (
        "doctor",
        "System health diagnostics",
        "lint-arwaky-cli doctor",
    ),
    (
        "config",
        "Show effective architecture config",
        "lint-arwaky-cli config",
    ),
    (
        "git",
        "Scan files changed since git base",
        "lint-arwaky-cli git --base develop",
    ),
    (
        "security",
        "Security vulnerability scan",
        "lint-arwaky-cli security ./src/",
    ),
    (
        "dependencies",
        "Dependency report",
        "lint-arwaky-cli dependencies ./src/",
    ),
    (
        "adapters",
        "List external lint adapters",
        "lint-arwaky-cli adapters",
    ),
    (
        "version",
        "Show version information",
        "lint-arwaky-cli version",
    ),
    (
        "init",
        "Initialize project configuration",
        "lint-arwaky-cli init",
    ),
    (
        "install",
        "Install adapter dependencies",
        "lint-arwaky-cli install",
    ),
    (
        "mcp-config",
        "Print MCP client configuration snippet",
        "lint-arwaky-cli mcp-config claude",
    ),
    (
        "install-hook",
        "Install git pre-commit hook",
        "lint-arwaky-cli install-hook",
    ),
    (
        "uninstall-hook",
        "Uninstall git pre-commit hook",
        "lint-arwaky-cli uninstall-hook",
    ),
    (
        "watch",
        "Watch for file changes and lint",
        "lint-arwaky-cli watch ./src/",
    ),
];

/// Metadata attached to each catalog entry.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CommandMetadataVO {
    pub description: DescriptionVO,
    pub example: Suggestion,
}

impl CommandMetadataVO {
    pub fn new(description: DescriptionVO, example: Suggestion) -> Self {
        Self {
            description,
            example,
        }
    }
}

impl std::fmt::Display for CommandMetadataVO {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({})", self.description, self.example)
    }
}

/// Derive the full command catalog from COMMAND_CATALOG (single source of truth).
pub fn command_catalog() -> HashMap<ActionName, CommandMetadataVO> {
    let mut catalog = HashMap::new();
    for (name, description, example) in COMMAND_CATALOG {
        catalog.insert(
            ActionName::from(*name),
            CommandMetadataVO::new(DescriptionVO::new(*description), Suggestion::new(*example)),
        );
    }
    catalog
}

// ─── Scan report types — now live in `shared::taxonomy_scan_report_vo` ──
pub use shared::DiagnosticSeverity;
pub use shared::PipelineDiagnostic;
pub use shared::PipelineError;
pub use shared::ScanReport;
