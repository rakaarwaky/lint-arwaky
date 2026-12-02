// PURPOSE: Module declarations for config-system (orchestrator, validators, providers)
pub mod agent_config_orchestrator;
pub use agent_config_orchestrator::ConfigOrchestrator;
pub mod capabilities_workspace_detector;
pub use capabilities_workspace_detector::WorkspaceDetector;
pub mod capabilities_parser_provider;
pub use capabilities_parser_provider::ConfigParserProvider;
pub mod agent_config_file_orchestrator;
pub mod capabilities_yaml_reader;
pub use agent_config_file_orchestrator::ConfigFileReader;
pub use capabilities_yaml_reader::ConfigYamlReader;
pub mod root_config_system_container;

// ── Merged mirror barrel: taxonomy and contract types ──
pub mod contract_config_file_reader_aggregate;
pub mod contract_config_orchestrator_aggregate;
pub mod contract_config_protocol;
pub mod taxonomy_config_system_error;
pub mod taxonomy_config_system_request;
pub mod taxonomy_config_system_response;
pub mod taxonomy_config_system_vo;
pub mod utility_config_architecture_rules;
pub mod utility_config_merger;
pub mod utility_config_parser;

pub use shared::taxonomy_language_vo;

// ─── Re-exports ────────────────────────────────────────────
// Barrel re-export pattern: allows consumers to import directly

// ── Contract traits ──
pub use contract_config_file_reader_aggregate::{
    ConfigFileRead, IConfigFileReadFs, IConfigFileReaderAggregate,
};
pub use contract_config_orchestrator_aggregate::IConfigOrchestratorAggregate;
pub use contract_config_protocol::IConfigMergeProtocol;
pub use contract_config_protocol::IConfigReadProtocol;
pub use contract_config_protocol::IWorkspaceMembersProtocol;
pub use taxonomy_config_system_vo::WorkspaceType;

// ── Taxonomy types ──
pub use shared::taxonomy_language_vo::ConfigLanguage;
pub use shared::taxonomy_layer_vo::OrphanRuleVO;
pub use taxonomy_config_system_error::ConfigError;
pub use taxonomy_config_system_request::ConfigRequest;
pub use taxonomy_config_system_response::ConfigResponse;
pub use taxonomy_config_system_vo::AdapterEntry;
pub use taxonomy_config_system_vo::AdapterStatus;
pub use taxonomy_config_system_vo::ArchitectureConfig;
pub use taxonomy_config_system_vo::ArchitectureRule;
pub use taxonomy_config_system_vo::ConfigKey;
pub use taxonomy_config_system_vo::ConfigResult;
pub use taxonomy_config_system_vo::ConfigSource;
pub use taxonomy_config_system_vo::NamingRuleVO;
pub use taxonomy_config_system_vo::ProjectConfig;
pub use taxonomy_config_system_vo::RoleRuleVO;
pub use taxonomy_config_system_vo::Thresholds;
pub use taxonomy_config_system_vo::ValidationResult;
pub use taxonomy_config_system_vo::WorkspaceInfo;
