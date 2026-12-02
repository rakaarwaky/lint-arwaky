// PURPOSE: git_hooks — feature crate for Git hook management and diff analysis

// ── Kernel/folded re-exports ────────────────────────────────────────────────
// git-hooks — contract and taxonomy types (folded from shared mirror mod.rs)
pub mod contract_git_hooks_aggregate;
pub mod contract_git_hooks_protocol;
pub mod taxonomy_git_hooks_constant;
pub mod taxonomy_git_hooks_error;
pub mod taxonomy_git_hooks_request;
pub mod taxonomy_git_hooks_response;
pub mod taxonomy_git_hooks_vo;

pub use contract_git_hooks_aggregate::IGitHooksAggregate;
pub use contract_git_hooks_protocol::{
    IConfigInitProtocol, IDiffDetectionProtocol, IHookInstallProtocol, IHookUninstallProtocol,
};

pub use taxonomy_git_hooks_constant::LINTABLE_EXTENSIONS;
pub use taxonomy_git_hooks_error::GitHookError;
pub use taxonomy_git_hooks_request::GitHooksRequest;
pub use taxonomy_git_hooks_response::GitHooksResponse;
pub use taxonomy_git_hooks_vo::{GitDiffDataVO, GitDiffSideVO, GitDiffStatus, HookIgnoreUpdateVO};

// ── Capabilities (concrete implementations) ──
pub mod capabilities_config_init;
pub mod capabilities_diff_checker;
pub mod capabilities_hook_installer;
pub mod capabilities_hook_uninstaller;

// ── Agent (orchestration) ──
pub mod agent_git_hooks_orchestrator;

// ── Root (composition, wiring) ──
pub mod root_git_hooks_container;
