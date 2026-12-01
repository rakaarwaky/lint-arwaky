//! # import-rules-lint-arwaky
//!
//! Enforces unidirectional dependency flow and structural boundary rules
//! across the 7-layer AES architecture (AES201–AES205).
//!
//! - **AES201**: Forbidden layer imports (unidirectional flow compliance).
//! - **AES202**: Mandatory layer imports (contract & aggregate enforcement).
//! - **AES203**: Unused import detection.
//! - **AES204**: Dummy/stub import & function detection.
//! - **AES205**: Circular dependency analysis (3-color DFS).

// ── Contract (protocol traits) ────────────────────────────────────────────────
pub mod contract_import_protocol;
pub mod contract_import_runner_aggregate;

// ── Taxonomy (VOs, constants, requests/responses) ────────────────────────────
pub mod taxonomy_import_rules_constant;
pub mod taxonomy_import_rules_error;
pub mod taxonomy_import_rules_request;
pub mod taxonomy_import_rules_response;
pub mod taxonomy_import_rules_vo;

// ── Utility (shared check mechanics) ──────────────────────────────────────────
pub mod utility_cycle_detector;
pub mod utility_dummy_detector;
pub mod utility_import_module_parser;
pub mod utility_import_resolver;
pub mod utility_import_symbol_extractor;
pub mod utility_scope_matcher;

// ── Capability (stateful check logic) ──
pub mod capabilities_cycle_import_analyzer;
pub mod capabilities_dummy_import_checker;
pub mod capabilities_import_forbidden_checker;
pub mod capabilities_import_mandatory_checker;
pub mod capabilities_import_unused_checker;

// ── Agent (orchestration) ──
pub mod agent_import_orchestrator;

// ── Root (composition, wiring) ──
pub mod root_import_rules_container;

// ─── Re-exports ────────────────────────────────────────────
pub use contract_import_protocol::ICycleImportProtocol;
pub use contract_import_protocol::IDummyImportCheckerProtocol;
pub use contract_import_protocol::IImportForbiddenProtocol;
pub use contract_import_protocol::IImportMandatoryProtocol;
pub use contract_import_protocol::IUnusedImportProtocol;
pub use contract_import_runner_aggregate::IImportRunnerAggregate;
pub use taxonomy_import_rules_constant::DEFAULT_SKIP_DIRS;
pub use taxonomy_import_rules_error::ImportError;
pub use taxonomy_import_rules_request::ImportRequest;
pub use taxonomy_import_rules_response::ImportResponse;
pub use taxonomy_import_rules_vo::AesImportViolation;
pub use taxonomy_import_rules_vo::DependencyEdge;
pub use taxonomy_import_rules_vo::GraphColorVO;
pub use taxonomy_import_rules_vo::ResolvedImport;
