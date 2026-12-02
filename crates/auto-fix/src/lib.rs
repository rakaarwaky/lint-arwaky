// ── Kernel/folded re-exports ────────────────────────────────────────────────
// auto-fix — taxonomy and contract types (folded from shared mirror mod.rs)
pub mod contract_fix_aggregate;
pub mod contract_fix_protocol;
pub mod taxonomy_auto_fix_constant;
pub mod taxonomy_auto_fix_event;
pub mod taxonomy_auto_fix_request;
pub mod taxonomy_auto_fix_response;
pub mod taxonomy_auto_fix_vo;
pub mod utility_word_boundary;

pub use contract_fix_aggregate::IFixAggregate;
pub use contract_fix_protocol::{
    IBlockMarkerFixProtocol, IBypassFixProtocol, ISymbolRenameProtocol, IUnusedImportFixProtocol,
    IViolationReportProtocol,
};
pub use taxonomy_auto_fix_constant::{FIXABLE_CODES, RUST_KEYWORDS};
pub use taxonomy_auto_fix_event::FixApplied;
pub use taxonomy_auto_fix_request::FixRequest;
pub use taxonomy_auto_fix_response::FixResponse;
pub use taxonomy_auto_fix_vo::{FailReason, FixOutcome, FixResult, SkipReason};
pub use utility_word_boundary::{strip_inline_comment, word_boundary_count, word_boundary_replace};

pub mod agent_fix_orchestrator;
pub use agent_fix_orchestrator::FixOrchestrator;

pub mod capabilities_bypass_fix;
pub use capabilities_bypass_fix::BypassFix;

pub mod capabilities_symbol_rename;
pub use capabilities_symbol_rename::SymbolRename;

pub mod capabilities_unused_import_fix;
pub use capabilities_unused_import_fix::UnusedImportFix;

pub mod capabilities_violation_report;
pub use capabilities_violation_report::ViolationReport;

pub mod capabilities_block_marker_fix;
pub use capabilities_block_marker_fix::BlockMarkerFix;

pub mod root_auto_fix_container;
