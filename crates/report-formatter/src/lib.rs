// PURPOSE: report-formatter — formatting capabilities for ScanReport output
//
// Provides text, JSON, SARIF, and JUnit formatters, each implementing its
// FR-ReportFormatter-NNN format seam. Consumed by cli-commands via
// IReportFormatterAggregate (agent layer). Exactly 4 FRs = 4 protocols = 4 capabilities.

// ── Kernel/folded re-exports ────────────────────────────────────────────────
// report-formatter — contract and taxonomy types (folded from shared mirror mod.rs)
pub mod contract_report_formatter_aggregate;
pub mod contract_report_formatter_protocol;
pub mod taxonomy_report_formatter_vo;

pub use contract_report_formatter_aggregate::IReportFormatterAggregate;
pub use contract_report_formatter_protocol::{
    IJUnitFormatProtocol, IJsonFormatProtocol, ISarifFormatProtocol, ITextFormatProtocol,
};

pub use taxonomy_report_formatter_vo::{
    JsonDiagnostic, JsonReportDto, JsonSummary, JsonViolation, SarifArtifactLocation, SarifDriver,
    SarifLocation, SarifLog, SarifMessage, SarifPhysicalLocation, SarifRegion, SarifResult,
    SarifRule, SarifRun, SarifTool,
};

pub mod agent_report_formatter_orchestrator;
pub use agent_report_formatter_orchestrator::{ReportFormatterDeps, ReportFormatterOrchestrator};
pub mod capabilities_json_formatter;
pub use capabilities_json_formatter::JsonFormatter;
pub mod capabilities_junit_formatter;
pub use capabilities_junit_formatter::{JunitFormatter, xml_escape};
pub mod capabilities_sarif_formatter;
pub use capabilities_sarif_formatter::SarifFormatter;
pub mod capabilities_text_formatter;
pub use capabilities_text_formatter::TextFormatter;
pub mod root_report_formatter_container;
