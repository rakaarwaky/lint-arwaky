pub use contract_maintenance_aggregate::IMaintenanceAggregate;
pub use contract_maintenance_protocol::{
    IAdapterHealthProtocol, ICacheCleanupProtocol, IDependencyReportProtocol, IDoctorProtocol,
    IProjectStatsProtocol, ISecurityScanProtocol, ISelfUpdateProtocol, IToolUpdateProtocol,
};
pub use taxonomy_maintenance_constant::GITHUB_REPO;
pub use taxonomy_maintenance_request::MaintenanceRequest;
pub use taxonomy_maintenance_response::MaintenanceResponse;

// ── Taxonomy types ──
pub use taxonomy_maintenance_vo::{
    DependencyInfo, DependencyReport, DoctorResultVO, HealthCheckAdapterVO, HealthCheckResult,
    MaintenanceStatsVO, SecurityFinding, SecurityScanReport, SelfUpdateResultVO, ToolOutput,
    ToolStatus, ToolchainDiagnostics,
};

// ── Kernel/folded re-exports ────────────────────────────────────────────────
// maintenance — contract and taxonomy types (folded from shared mirror mod.rs)
pub mod contract_maintenance_aggregate;
pub mod contract_maintenance_protocol;
pub mod taxonomy_maintenance_constant;
pub mod taxonomy_maintenance_request;
pub mod taxonomy_maintenance_response;
pub mod taxonomy_maintenance_vo;
pub mod utility_maintenance_helpers;

pub mod agent_maintenance_orchestrator;
pub use agent_maintenance_orchestrator::{MaintenanceCommandsOrchestrator, MaintenanceDeps};

pub mod capabilities_project_stats_checker;
pub use capabilities_project_stats_checker::ProjectStatsChecker;
pub mod capabilities_cache_cleanup_checker;
pub use capabilities_cache_cleanup_checker::CacheCleanupChecker;
pub mod capabilities_tool_update_checker;
pub use capabilities_tool_update_checker::ToolUpdateChecker;
pub mod capabilities_doctor_checker;
pub use capabilities_doctor_checker::DoctorChecker;
pub mod capabilities_adapter_health_checker;
pub use capabilities_adapter_health_checker::AdapterHealthChecker;
pub mod capabilities_security_scan_checker;
pub use capabilities_security_scan_checker::SecurityScanChecker;
pub mod capabilities_dependency_report_checker;
pub use capabilities_dependency_report_checker::DependencyReportChecker;
pub mod capabilities_self_update_checker;
pub use capabilities_self_update_checker::SelfUpdateChecker;

pub mod root_maintenance_container;
