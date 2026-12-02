// ── Kernel/folded re-exports ────────────────────────────────────────────────
// project-setup — contract and taxonomy types (folded from shared mirror mod.rs)
pub mod contract_setup_aggregate;
pub mod contract_setup_protocol;
pub mod taxonomy_project_setup_request;
pub mod taxonomy_project_setup_response;
pub mod taxonomy_project_setup_vo;
pub mod utility_project_setup_helpers;

pub use contract_setup_aggregate::ISetupAggregate;
pub use contract_setup_protocol::{
    IAdapterInstallationProtocol, IConfigTemplateProtocol, IConfigWritingProtocol,
    IEnvGenerationProtocol, IFilePathExistenceProtocol, ILanguageDetectionProtocol,
    IMcpConfigGenerationProtocol, IPreFlightProtocol,
};

pub use contract_setup_aggregate::SetupMgmtProtocol;
pub use taxonomy_project_setup_request::SetupRequest;
pub use taxonomy_project_setup_response::SetupResponse;

pub use taxonomy_project_setup_vo::{
    CreateConfigDirResult, McpBinaryNameVO, PackageManagerStatus, PreFlightResult,
    ProjectLanguageVO, ProjectLanguagesVO, SetupError, WriteConfigResult,
};

// ── Capabilities (setup processing, adapter) ──
pub mod capabilities_env_generator;
pub mod capabilities_language_detector;
pub mod capabilities_mcp_config_generator;
pub mod capabilities_setup_installer_adapter;

// ── Agent (orchestration) ──
pub mod agent_setup_orchestrator;

// ── Root (composition, wiring) ──
pub mod root_project_setup_container;
