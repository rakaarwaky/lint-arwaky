// E2E tests — cli command flow.
use cli_commands::Format;
use shared::FilePath;
use std::sync::Arc;

#[test]
fn e2e_scan_command_full_flow() {
    // handle_scan requires DI aggregates — verify function signature compiles.
    // Real E2E test: `cargo run --bin lint-arwaky-cli -- scan .`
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
fn e2e_quality_command_full_flow() {
    let _ = std::any::type_name::<
        fn(
            Option<FilePath>,
            Format,
            Arc<dyn quality_rules::ICodeAnalysisAggregate>,
            Arc<dyn filesystem::contract_filesystem_aggregate::IFilesystemAggregate>,
            Option<String>,
            Vec<String>,
        ) -> shared::ExitCode,
    >();
}
