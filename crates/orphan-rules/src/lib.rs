// PURPOSE: Module declarations for orphan-rules (dead code detector)

// ── Contract (protocol traits) ────────────────────────────────────────────────
pub mod contract_orphan_aggregate;
pub mod contract_orphan_protocol;

// ── Taxonomy (VOs, constants, requests/responses) ────────────────────────────
pub mod taxonomy_orphan_rules_constant;
pub mod taxonomy_orphan_rules_request;
pub mod taxonomy_orphan_rules_response;
pub mod taxonomy_orphan_rules_vo;

// ── Utility (shared check mechanics) ──────────────────────────────────────────
pub mod utility_orphan_filename;
pub mod utility_orphan_graph;
pub mod utility_orphan_paths;
pub mod utility_orphan_progress;
pub mod utility_parser_dispatcher;
pub mod utility_python_parser;
pub mod utility_rust_parser;
pub mod utility_ts_parser;

// ── Capability (stateful check logic) ──
pub mod capabilities_orphan_agent_analyzer;
pub mod capabilities_orphan_capabilities_analyzer;
pub mod capabilities_orphan_contract_analyzer;
pub mod capabilities_orphan_surfaces_analyzer;
pub mod capabilities_orphan_taxonomy_analyzer;
pub mod capabilities_orphan_utility_analyzer;

// ── Agent (orchestration) ──
pub mod agent_orphan_orchestrator;

// ── Root (composition, wiring) ──
pub mod root_orphan_detector_container;

// ─── Re-exports ────────────────────────────────────────────
pub use contract_orphan_aggregate::IOrphanAggregate;
pub use contract_orphan_protocol::IAgentOrphanProtocol;
pub use contract_orphan_protocol::ICapabilitiesOrphanProtocol;
pub use contract_orphan_protocol::IContractOrphanProtocol;
pub use contract_orphan_protocol::IOrphanParserProtocol;
pub use contract_orphan_protocol::ISurfacesOrphanProtocol;
pub use contract_orphan_protocol::ITaxonomyOrphanProtocol;
pub use contract_orphan_protocol::IUtilityOrphanProtocol;
pub use taxonomy_orphan_rules_constant::CONSUMER_LAYERS;
pub use taxonomy_orphan_rules_constant::SURFACE_SEVERITY;
pub use taxonomy_orphan_rules_constant::TAXONOMY_RESCUERS;
pub use taxonomy_orphan_rules_request::OrphanRequest;
pub use taxonomy_orphan_rules_response::OrphanResponse;
pub use taxonomy_orphan_rules_vo::AesOrphanViolation;
pub use taxonomy_orphan_rules_vo::AstImportVO;
pub use taxonomy_orphan_rules_vo::AstModDeclVO;
pub use taxonomy_orphan_rules_vo::AstStructDefVO;
pub use taxonomy_orphan_rules_vo::AstTraitDefVO;
pub use taxonomy_orphan_rules_vo::AstTraitImplVO;
pub use taxonomy_orphan_rules_vo::FileParseResultVO;
pub use taxonomy_orphan_rules_vo::FilePathSet;
pub use taxonomy_orphan_rules_vo::IdentifierVisitor;
pub use taxonomy_orphan_rules_vo::OrphanEntryPatternListVO;
pub use taxonomy_orphan_rules_vo::OrphanFileListVO;
pub use taxonomy_orphan_rules_vo::PythonParseResultVO;
pub use taxonomy_orphan_rules_vo::RustParseResultVO;
pub use taxonomy_orphan_rules_vo::TsParseResultVO;
pub use taxonomy_orphan_rules_vo::extract_idents_from_stream;
pub use utility_orphan_paths::{
    is_path_alive, normalize_rel_path, paths_equivalent, summarize_names,
};
pub use utility_orphan_progress::{PROGRESS_INTERVAL, ctrl_c_flag};
pub use utility_parser_dispatcher::is_supported;
pub use utility_parser_dispatcher::parse_file_content;
