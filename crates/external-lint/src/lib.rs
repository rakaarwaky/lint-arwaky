// PURPOSE: Module declarations for external-lint (external linter adapters)

// ── Contract (protocol traits) ────────────────────────────────────────────────
pub mod contract_external_lint_aggregate;
pub mod contract_external_lint_protocol;

// ── Taxonomy (VOs, constants, requests/responses) ────────────────────────────
pub mod taxonomy_duration_vo;
pub mod taxonomy_external_lint_request;
pub mod taxonomy_external_lint_response;
pub mod taxonomy_external_lint_vo;

// ── Utility (shared check mechanics) ──────────────────────────────────────────
pub mod utility_extension_guard;
pub mod utility_output_normalization;
pub mod utility_path_normalization;

// ── Capability (stateful check logic) ──
pub mod capabilities_cargo_dir_resolver;
pub mod capabilities_command_executor;
pub mod capabilities_external_lint_selector;
pub mod capabilities_js_tool_resolver;
pub mod capabilities_output_normalizer;
pub use capabilities_output_normalizer::OutputNormalizer;
pub mod capabilities_stdio_client;
pub use capabilities_stdio_client::StdioClient;
pub mod capabilities_js_eslint_adapter;
pub use capabilities_js_eslint_adapter::ESLintAdapter;
pub mod capabilities_js_prettier_adapter;
pub use capabilities_js_prettier_adapter::PrettierAdapter;
pub mod capabilities_js_tsc_adapter;
pub use capabilities_js_tsc_adapter::TSCAdapter;
pub mod capabilities_py_bandit_adapter;
pub use capabilities_py_bandit_adapter::BanditAdapter;
pub mod capabilities_py_mypy_adapter;
pub use capabilities_py_mypy_adapter::MyPyAdapter;
pub mod capabilities_py_ruff_adapter;
pub use capabilities_py_ruff_adapter::RuffAdapter;
pub mod capabilities_rs_audit_adapter;
pub use capabilities_rs_audit_adapter::CargoAuditAdapter;
pub mod capabilities_rs_clippy_adapter;
pub use capabilities_rs_clippy_adapter::RustLinterAdapter;
pub mod capabilities_rs_fmt_adapter;
pub use capabilities_rs_fmt_adapter::RustFmtAdapter;
pub mod capabilities_secrets_gitleaks_adapter;
pub use capabilities_secrets_gitleaks_adapter::GitleaksAdapter;

// ── Agent (orchestration) ──
pub mod agent_external_lint_orchestrator;

// ── Root (composition, wiring) ──
pub mod root_external_lint_container;
pub use root_external_lint_container::ExternalLintContainer;

// ─── Re-exports ────────────────────────────────────────────
// Barrel re-export pattern: allows consumers to import directly

// ── Capability contract traits (FR-001 through FR-003) ──
pub use contract_external_lint_aggregate::IExternalLintAggregate;
pub use contract_external_lint_protocol::IExternalLintSelectorProtocol;
pub use contract_external_lint_protocol::ILinterAdapterProtocol;
pub use contract_external_lint_protocol::INormalizeProtocol;

// ── Utility protocols (technical helpers, not business FRs) ──
pub use contract_external_lint_protocol::ICargoDirProtocol;
pub use contract_external_lint_protocol::ICommandExecutorProtocol;
pub use contract_external_lint_protocol::IJsToolResolutionProtocol;

// ── Taxonomy VOs ──
pub use taxonomy_duration_vo::Timeout;
pub use taxonomy_external_lint_request::ExternalLintRequest;
pub use taxonomy_external_lint_response::ExternalLintResponse;
pub use taxonomy_external_lint_vo::ExternalLintContext;
pub use utility_output_normalization::strip_ansi_escapes;

pub use shared::taxonomy_adapter_error::{AdapterError, ScanError, ValidationError};

/// Convert between the two `LinterOperationError` types in the shared crate.
/// `common::LinterOperationError` is used by the external-lint protocol seams.
/// `shared::LinterOperationError` is used by `ILinterAdapterProtocol`.
pub(crate) fn convert_executor_error(
    e: shared::taxonomy_adapter_error::LinterOperationError,
) -> shared::LinterOperationError {
    use shared::LinterOperationError as QaErr;
    use shared::taxonomy_adapter_error::LinterOperationError as CommonErr;
    match e {
        CommonErr::Scan(s) => QaErr::Scan(s),
        CommonErr::Adapter(a) => QaErr::Adapter(a),
    }
}

/// Map a raw subprocess failure onto the scan error the caller expects (FR-006).
pub(crate) fn map_scan_error(
    e: anyhow::Error,
    path: shared::taxonomy_path_vo::FilePath,
    adapter_name: Option<shared::taxonomy_adapter_name_vo::AdapterName>,
) -> shared::taxonomy_adapter_error::LinterOperationError {
    use shared::ScanError;
    use shared::taxonomy_common_vo::ErrorMessage;
    shared::taxonomy_adapter_error::LinterOperationError::Scan(ScanError {
        path,
        message: ErrorMessage::new(e.to_string()),
        error_code: None,
        adapter_name,
        cause: None,
        error_id: shared::ErrorId::raw(2),
    })
}

/// Map a raw subprocess failure onto the adapter error the caller expects (FR-006).
pub(crate) fn map_adapter_error(
    e: anyhow::Error,
    adapter_name: shared::taxonomy_adapter_name_vo::AdapterName,
) -> shared::taxonomy_adapter_error::LinterOperationError {
    use shared::taxonomy_adapter_error::AdapterError;
    use shared::taxonomy_common_vo::ErrorMessage;
    shared::taxonomy_adapter_error::LinterOperationError::Adapter(AdapterError::new(
        adapter_name,
        ErrorMessage::new(e.to_string()),
    ))
}

/// Map a raw subprocess failure onto the adapter error type used by
/// `ILinterAdapterProtocol` implementations (shared_quality_rules).
/// Shared by `rs_audit`, `rs_clippy`, and `rs_fmt` adapters.
pub(crate) fn map_executor_err(
    e: anyhow::Error,
    adapter_name: shared::taxonomy_adapter_name_vo::AdapterName,
) -> shared::LinterOperationError {
    shared::LinterOperationError::Adapter(shared::taxonomy_adapter_error::AdapterError::new(
        adapter_name,
        shared::taxonomy_common_vo::ErrorMessage::new(e.to_string()),
    ))
}
