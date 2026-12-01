// PURPOSE: Module declarations for quality-rules (checkers, container, orchestrator)

// ── Contract (protocol traits) ────────────────────────────────────────────────
pub mod contract_code_analysis_aggregate;
pub mod contract_quality_protocol;

// ── Taxonomy (VOs, constants, requests/responses) ────────────────────────────
pub mod taxonomy_quality_rules_request;
pub mod taxonomy_quality_rules_response;
pub mod taxonomy_quality_rules_vo;

// ── Kernel re-exports (from shared crate, folded in during L1 merge) ──
pub use shared::taxonomy_adapter_error;
pub use shared::taxonomy_adapter_error::LinterOperationError;
pub use shared::taxonomy_code_analysis_vo;
pub use shared::taxonomy_code_analysis_vo::CodeAnalysisRuleVO;
pub use shared::taxonomy_language_vo::Language;

// ── Utility (shared check mechanics) ──────────────────────────────────────────
pub mod utility_bypass_detector;
pub mod utility_code_duplication_detector;
pub mod utility_compliance_checker;
pub mod utility_compliance_score;
pub mod utility_language_mapper;
pub mod utility_mandatory_checker;
pub mod utility_violation_formatter;

// ── Capability (stateful check logic) ──
pub mod capabilities_mandatory_definition_checker;
pub use capabilities_mandatory_definition_checker::MandatoryDefinitionChecker;
pub mod capabilities_dead_inheritance_checker;
pub use capabilities_dead_inheritance_checker::DeadInheritanceChecker;
pub mod capabilities_line_checker;
pub use capabilities_line_checker::ArchLineChecker;
pub mod capabilities_check_bypass_checker;
pub use capabilities_check_bypass_checker::BypassChecker;
pub mod capabilities_code_duplication_analyzer;
pub use capabilities_code_duplication_analyzer::CodeDuplicationAnalyzer;

// ── Agent (orchestration) ──
pub mod agent_quality_orchestrator;
pub use agent_quality_orchestrator::CodeAnalysisOrchestrator;

// ── Root (composition, wiring) ──
pub mod root_quality_rules_container;
pub use root_quality_rules_container::CodeAnalysisContainer;

// ─── Re-exports ────────────────────────────────────────────
// Barrel re-export pattern: allows consumers to import directly

// ── Contract traits ──
pub use contract_code_analysis_aggregate::ICodeAnalysisAggregate;
pub use contract_quality_protocol::IBypassCheckerProtocol;
pub use contract_quality_protocol::ICodeMetricAnalyzerProtocol;
pub use contract_quality_protocol::IDeadInheritanceProtocol;
pub use contract_quality_protocol::ILineCheckerProtocol;
pub use contract_quality_protocol::IMandatoryClassProtocol;
pub use taxonomy_quality_rules_request::CodeAnalysisRequest;
pub use taxonomy_quality_rules_response::CodeAnalysisResponse;

// ── Taxonomy types ──
pub use taxonomy_quality_rules_vo::AesCodeAnalysisViolation;
pub use taxonomy_quality_rules_vo::OrphanIndicatorResult;
pub use taxonomy_quality_rules_vo::ViolationKind;
pub use taxonomy_quality_rules_vo::WORD_PATTERN_TOKENS;

pub use utility_compliance_checker::contains_critical_severity;
