// PURPOSE: Module declarations for cli-commands (Smart Surface)
pub mod surface_ci_command;
pub mod surface_config_command;
pub mod surface_fix_command;
pub mod surface_git_command;
pub mod surface_maintenance_command;
pub mod surface_plugin_command;
pub mod surface_report_command;
pub mod surface_scan_command;
pub mod surface_setup_command;
pub mod surface_watch_command;

// ── Merged mirror barrel: taxonomy and utility types ──
pub mod taxonomy_action_vo;
pub mod taxonomy_cli_commands_request;
pub mod taxonomy_cli_commands_vo;
pub mod utility_output_text_formatter;
pub mod utility_report_delta;
pub mod utility_report_renderer;
pub mod utility_report_snapshot;

pub use shared::MemberDelta;
pub use shared::ReportDelta;
pub use shared::ReportSnapshot;
pub use shared::SnapshotStore;
pub use shared::taxonomy_fix_delta_vo::FixDelta;
pub use shared::taxonomy_format_vo::Format;
pub use shared::taxonomy_lint_vo as taxonomy_result_vo;
pub use shared::taxonomy_lint_vo::LintResult;
pub use shared::taxonomy_lint_vo::LintResultList;
pub use shared::taxonomy_scan_scope_vo::MEMBER_DIRS;
pub use shared::taxonomy_scan_scope_vo::ScanMode;
pub use shared::taxonomy_scan_scope_vo::ScanRequest;
pub use shared::taxonomy_scan_scope_vo::ScanScope;
pub use shared::taxonomy_scan_scope_vo::ScanTarget;
pub use shared::taxonomy_scan_scope_vo::classify_scan_scope;
pub use taxonomy_action_vo::ActionName;
pub use taxonomy_cli_commands_vo::DiagnosticSeverity;
pub use taxonomy_cli_commands_vo::PipelineDiagnostic;
pub use taxonomy_cli_commands_vo::PipelineError;
pub use taxonomy_cli_commands_vo::ScanGroup;
pub use taxonomy_cli_commands_vo::ScanReport;
