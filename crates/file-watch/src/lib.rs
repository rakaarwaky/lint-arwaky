// PURPOSE: Module declarations for file-watch (provider, analyzer, orchestrator, container)

// ── Kernel/folded re-exports ────────────────────────────────────────────────
// file-watch — taxonomy and contract types (folded from shared mirror mod.rs)
pub mod contract_watch_aggregate;
pub mod contract_watch_protocol;
pub mod taxonomy_file_watch_error;
pub mod taxonomy_file_watch_request;
pub mod taxonomy_file_watch_response;
pub mod taxonomy_file_watch_vo;

pub use contract_watch_aggregate::IWatchAggregate;
pub use contract_watch_protocol::{
    IChangeFilterProtocol, IChangeLintProtocol, IWatchLifecycleProtocol,
};

pub use taxonomy_file_watch_error::WatchServiceError;
pub use taxonomy_file_watch_request::WatchRequest;
pub use taxonomy_file_watch_response::WatchResponse;
pub use taxonomy_file_watch_vo::{
    ChangeLintSummary, GitDiffResultVO, WatchConfig, WatchEvent, WatchEventKind, WatchOutputEvent,
};

pub mod capabilities_change_filter;
pub use capabilities_change_filter::ChangeFilter;

pub mod capabilities_change_lint;
pub use capabilities_change_lint::ChangeLintHandler;

pub mod capabilities_notify_provider;
pub use capabilities_notify_provider::NotifyWatchProvider;

pub mod agent_watch_orchestrator;
pub use agent_watch_orchestrator::WatchOrchestrator;

pub mod root_file_watch_container;
pub use root_file_watch_container::FileWatchContainer;
