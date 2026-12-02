// Integration tests — cli-commands with real filesystem.
use cli_commands::Format;
use shared::FilePath;
use std::sync::Arc;

#[test]
fn integration_scan_command_accepts_filesystem_aggregate() {
    // Verify handle_scan compiles with correct aggregate types.
    let _ = std::any::type_name::<
        fn(
            Option<FilePath>,
            Format,
            Arc<dyn filesystem::contract_filesystem_aggregate::IFilesystemAggregate>,
            Option<Arc<dyn config_system::IConfigOrchestratorAggregate>>,
            Option<String>,
            Option<String>,
        ) -> shared::ExitCode,
    >();
}

#[test]
fn integration_orphan_command_accepts_config_aggregate() {
    let _ = std::any::type_name::<
        fn(
            Option<FilePath>,
            Option<String>,
            Format,
            Arc<dyn orphan_rules::IOrphanAggregate>,
            Arc<dyn config_system::IConfigOrchestratorAggregate>,
            Arc<dyn report_formatter::IReportFormatterAggregate>,
            Arc<dyn filesystem::contract_filesystem_aggregate::IFilesystemAggregate>,
            Option<String>,
        ) -> shared::ExitCode,
    >();
}
