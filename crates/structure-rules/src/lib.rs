// PURPOSE: structure-rules — AES701 kernel-crate purity, AES702 feature health
// (capabilities + orchestrator + root-container wiring), AES703 surface purity,
// AES704 test-suite coverage, AES705 member-root placement, AES706 PR-id to crate-folder alignment

// ── Contract (protocol traits) ────────────────────────────────────────────────
pub mod contract_structure_aggregate;
pub mod contract_structure_protocol;

// ── Taxonomy (VOs, constants, requests/responses) ────────────────────────────
pub mod taxonomy_structure_rules_constant;
pub mod taxonomy_structure_rules_request;
pub mod taxonomy_structure_rules_response;
pub mod taxonomy_structure_rules_vo;

// ── Utility (shared check mechanics) ──────────────────────────────────────────
pub mod utility_structure_parsers;

// ── Capability (stateful check logic) ──
pub mod capabilities_feature_health_auditor;
pub use capabilities_feature_health_auditor::FeatureHealthAuditor;
pub mod capabilities_member_root_placement_auditor;
pub use capabilities_member_root_placement_auditor::MemberRootPlacementAuditor;
pub mod capabilities_requirement_folder_parity;
pub use capabilities_requirement_folder_parity::RequirementFolderParity;
pub mod capabilities_shared_purity_auditor;
pub use capabilities_shared_purity_auditor::SharedPurityAuditor;
pub mod capabilities_surface_purity_auditor;
pub use capabilities_surface_purity_auditor::SurfacePurityAuditor;
pub mod capabilities_test_suite_coverage_auditor;
pub use capabilities_test_suite_coverage_auditor::TestSuiteCoverageAuditor;

// ── Agent (orchestration) ──
pub mod agent_structure_orchestrator;
pub use agent_structure_orchestrator::StructureOrchestrator;

// ── Root (composition, wiring) ──
pub mod root_structure_rules_container;
pub use root_structure_rules_container::RootStructureRulesContainer;

// ─── Re-exports ────────────────────────────────────────────
pub use contract_structure_aggregate::IStructureAggregate;
pub use contract_structure_protocol::{
    IStructureFeatureHealthProtocol, IStructureMemberRootProtocol, IStructurePrLaProtocol,
    IStructureSharedPurityProtocol, IStructureSurfacePurityProtocol, IStructureTestSuiteProtocol,
};
pub use taxonomy_structure_rules_constant::*;
pub use taxonomy_structure_rules_request::{StructureFinding, StructureRequest};
pub use taxonomy_structure_rules_response::StructureResponse;
pub use taxonomy_structure_rules_vo::{FolderInventory, LayerFile};
