// doc-rules — structural invariants for the AES document chain (AES601–AES610)

// ── Contract (protocol traits) ───────────────────────────────────────────────
pub mod contract_doc_aggregate;
pub mod contract_doc_protocol;

// ── Taxonomy (VOs, constants, requests/responses) ────────────────────────────
pub mod taxonomy_doc_audit_context_vo;
pub mod taxonomy_doc_h2_contract_vo;
pub mod taxonomy_doc_rules_constant;
pub mod taxonomy_doc_rules_defect_vo;
pub mod taxonomy_doc_rules_request;
pub mod taxonomy_doc_rules_response;
pub mod taxonomy_doc_rules_template_vo;
pub mod taxonomy_doc_rules_violation_vo;
pub mod taxonomy_doc_section_vo;

// ── Capability (stateful check logic) ────────────────────────────────
// One file per AES document type: each answers ALL invariants scoped to one
// doc type behind one per-doc protocol trait.
pub mod capabilities_doc_agents;
pub mod capabilities_doc_architecture;
pub mod capabilities_doc_backlog;
pub mod capabilities_doc_contributing;
pub mod capabilities_doc_data;
pub mod capabilities_doc_design;
pub mod capabilities_doc_frd;
pub mod capabilities_doc_prd;
pub mod capabilities_doc_readme;
pub mod capabilities_doc_roadmap;

// ── Utility (shared check mechanics) ─────────────────────────────────
pub mod utility_capabilities_doc_h2_checks;
pub mod utility_doc_aspect_entry_checks;
pub mod utility_doc_collector;
pub mod utility_doc_common_checks;
pub mod utility_doc_entry_regexes;
pub mod utility_doc_fr_format_checks;
pub mod utility_doc_line_drift;
pub mod utility_markdown_scanner;
pub mod utility_protocol_counter;

// ── Agent (orchestration) ─────────────────────────────────────────────
pub mod agent_doc_orchestrator;

// ── Root (composition, wiring) ───────────────────────────────────────────────
pub mod root_doc_rules_container;

// Build-time generated doc-linter shape constants (required H2s, table
// column headers, fixed row labels), extracted from the
// `references/*/template.md` files by `build.rs` via Comrak.
mod doc_generated {
    include!(concat!(env!("OUT_DIR"), "/doc_generated.rs"));
}

// The generated shape constants are re-exported through
// `taxonomy_doc_rules_constant` (which does `pub use super::doc_generated::*;`),
// so `pub use taxonomy_doc_rules_constant::*;` below is the public surface.

// ─── Re-exports ────────────────────────────────────────────
pub use contract_doc_aggregate::IDocRunnerAggregate;
pub use contract_doc_protocol::{
    IAgentsDocProtocol, IArchitectureDocProtocol, IBacklogDocProtocol, IContributingDocProtocol,
    IDataDocProtocol, IDesignDocProtocol, IPrdDocProtocol, IReadmeDocProtocol, IRoadmapDocProtocol,
};
pub use taxonomy_doc_audit_context_vo::{
    DocAuditContext, DocRulesConfig, MemberDescriptor, MemberRole, StrictModeOverride,
};
pub use taxonomy_doc_rules_constant::*;
pub use taxonomy_doc_rules_request::{DocFinding, DocRequest, DocSource};
pub use taxonomy_doc_rules_response::DocResponse;
pub use taxonomy_doc_rules_template_vo::{TEMPLATE_PROFILES, TemplateProfile};
pub use taxonomy_doc_section_vo::Section;
