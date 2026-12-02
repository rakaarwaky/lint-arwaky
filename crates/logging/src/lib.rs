// PURPOSE: logging — tracing subscriber init + verbose-flag plumbing.
// Centralizes EnvFilter construction, audit-target constant, and the
// LogVerbosity type so CLI, MCP, and TUI entry points share one
// filter string instead of duplicating "warn,lint_arwaky::audit=info".

pub mod agent_logging_orchestrator;
pub mod capabilities_filter_build;
pub mod capabilities_phase_timer;
pub mod capabilities_subscriber_init;
pub mod capabilities_walker_reporter;
pub mod root_logging_container;

pub use agent_logging_orchestrator::LoggingOrchestrator;
pub use capabilities_subscriber_init::SubscriberInit;
pub use root_logging_container::LoggingContainer;

// ── Kernel/folded re-exports ────────────────────────────────────────────────
// shared-logging — taxonomy and contract types for the logging feature
pub mod contract_logging_aggregate;
pub mod contract_logging_protocol;
pub mod taxonomy_logging_request;
pub mod taxonomy_logging_response;
pub mod taxonomy_logging_vo;

pub use contract_logging_aggregate::ILoggingAggregate;
pub use contract_logging_protocol::{
    IFilterBuildProtocol, IPhaseTimerProtocol, ISubscriberInstallProtocol, IWalkerReportProtocol,
};

// Backward-compat alias: the old single-trait seam kept as a type alias so
// that existing code importing ISubscriberInitProtocol continues to resolve.
pub use contract_logging_protocol::ISubscriberInstallProtocol as ISubscriberInitProtocol;

pub use taxonomy_logging_request::{LoggingRequest, LoggingRequestKind};
pub use taxonomy_logging_response::{LoggingResponse, LoggingResponseKind};
pub use taxonomy_logging_vo::{AUDIT_TARGET, LogVerbosity, PhaseTimerVO, SkipReason};
