// PURPOSE: Module declarations for role-rules (role auditors, orchestrator, container)

/// Whole-file line marker: a finding that applies to the entire file rather
/// than a specific declaration. Renderers display this as `file`.
pub const WHOLE_FILE: usize = 0;

// ── Contract (protocol traits) ────────────────────────────────────────────────
pub mod contract_role_protocol;
pub mod contract_role_runner_aggregate;

// ── Taxonomy (VOs, constants, entities, requests/responses) ──────────────────
pub mod taxonomy_role_rules_constant;
pub mod taxonomy_role_rules_entity;
pub mod taxonomy_role_rules_request;
pub mod taxonomy_role_rules_response;
pub mod taxonomy_role_rules_vo;

// ── Utility (shared check mechanics) ──────────────────────────────────────────
pub mod utility_agent_role_checker;
pub mod utility_agent_role_io_checker;
pub mod utility_capabilities_role_checker;
pub mod utility_contract_role_checker;
pub mod utility_role_reference_scanner;
pub mod utility_signature_parser;
pub mod utility_utility_role_checker;

// ── Capability (stateful check logic) ──
pub mod capabilities_agent_python_role_auditor;
pub mod capabilities_agent_rust_role_auditor;
pub mod capabilities_agent_ts_role_auditor;
pub mod capabilities_capabilities_python_role_auditor;
pub mod capabilities_capabilities_rust_role_auditor;
pub mod capabilities_capabilities_ts_role_auditor;
pub mod capabilities_contract_python_role_auditor;
pub mod capabilities_contract_rust_role_auditor;
pub mod capabilities_contract_ts_role_auditor;
pub mod capabilities_role_classifier;
pub mod capabilities_surface_role_auditor;
pub mod capabilities_taxonomy_role_auditor;
pub mod capabilities_utility_python_role_auditor;
pub mod capabilities_utility_rust_role_auditor;
pub mod capabilities_utility_ts_role_auditor;

// ── Agent (orchestration) ──
pub mod agent_role_orchestrator;

// ── Root (composition, wiring) ──
pub mod root_role_rules_container;

// ─── Re-exports ────────────────────────────────────────────
pub use agent_role_orchestrator::RoleCheckerDeps;
pub use agent_role_orchestrator::RoleOrchestrator;
pub use capabilities_agent_python_role_auditor::AgentPythonRoleAuditor;
pub use capabilities_agent_rust_role_auditor::AgentRustRoleAuditor;
pub use capabilities_agent_ts_role_auditor::AgentTsRoleAuditor;
pub use capabilities_capabilities_python_role_auditor::CapabilitiesPythonRoleAuditor;
pub use capabilities_capabilities_rust_role_auditor::CapabilitiesRustRoleAuditor;
pub use capabilities_capabilities_ts_role_auditor::CapabilitiesTypeScriptRoleAuditor;
pub use capabilities_contract_python_role_auditor::ContractPythonRoleAuditor;
pub use capabilities_contract_rust_role_auditor::ContractRustRoleAuditor;
pub use capabilities_contract_ts_role_auditor::ContractTypeScriptRoleAuditor;
pub use capabilities_role_classifier::RoleClassifier;
pub use capabilities_surface_role_auditor::SurfaceRoleChecker;
pub use capabilities_taxonomy_role_auditor::TaxonomyRoleChecker;
pub use capabilities_utility_python_role_auditor::UtilityPythonRoleAuditor;
pub use capabilities_utility_rust_role_auditor::UtilityRustRoleAuditor;
pub use capabilities_utility_ts_role_auditor::UtilityTypeScriptRoleAuditor;
pub use contract_role_protocol::IAgentRoleProtocol;
pub use contract_role_protocol::ICapabilitiesRoleProtocol;
pub use contract_role_protocol::IClassificationProtocol;
pub use contract_role_protocol::IContractRoleProtocol;
pub use contract_role_protocol::ISurfaceRoleProtocol;
pub use contract_role_protocol::ITaxonomyRoleProtocol;
pub use contract_role_protocol::IUtilityRoleProtocol;
pub use contract_role_runner_aggregate::IRoleRunnerAggregate;
pub use root_role_rules_container::RoleContainer as RootRoleRulesContainer;
pub use taxonomy_role_rules_constant::*;
pub use taxonomy_role_rules_request::RoleRequest;
pub use taxonomy_role_rules_response::RoleResponse;
pub use taxonomy_role_rules_vo::AesRoleViolation;
pub use taxonomy_role_rules_vo::CapabilityBlockMarker;
pub use taxonomy_role_rules_vo::LayerNames;
pub use taxonomy_role_rules_vo::all_core_layers;
pub use taxonomy_role_rules_vo::core_layer_names;
pub use taxonomy_role_rules_vo::layer_agent;
pub use taxonomy_role_rules_vo::layer_capabilities;
pub use taxonomy_role_rules_vo::layer_contract;
pub use taxonomy_role_rules_vo::layer_global;
pub use taxonomy_role_rules_vo::layer_root;
pub use taxonomy_role_rules_vo::layer_surfaces;
pub use taxonomy_role_rules_vo::layer_taxonomy;
pub use taxonomy_role_rules_vo::layer_utility;
