// PURPOSE: ScanRequest VO — request payload for the analysis pipeline.
// The underlying types now live in `shared::taxonomy_scan_scope_vo`; this
// module re-exports them so existing `cli_commands::taxonomy_cli_commands_request::`
// paths keep compiling.
pub use shared::taxonomy_scan_scope_vo::MEMBER_DIRS;
pub use shared::taxonomy_scan_scope_vo::ScanMode;
pub use shared::taxonomy_scan_scope_vo::ScanRequest;
pub use shared::taxonomy_scan_scope_vo::ScanScope;
pub use shared::taxonomy_scan_scope_vo::ScanTarget;
pub use shared::taxonomy_scan_scope_vo::classify_scan_scope;
