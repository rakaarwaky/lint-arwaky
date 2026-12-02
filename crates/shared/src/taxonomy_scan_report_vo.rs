// PURPOSE: Scan-report pipeline VOs — severity, diagnostics, errors, and the
// aggregate ScanReport. Shared by every surface that renders lint results.
use std::collections::HashSet;

use crate::taxonomy_common_vo::Score;
use crate::taxonomy_lint_vo::LintResult;
use crate::taxonomy_severity_vo::Severity;

/// Severity level for pipeline diagnostics.
#[derive(Debug, Clone)]
pub enum DiagnosticSeverity {
    Info,
    Warning,
    Error,
}

/// A diagnostic message from a pipeline subsystem.
pub struct PipelineDiagnostic {
    pub source: String,
    pub message: String,
    pub severity: DiagnosticSeverity,
    /// File the diagnostic refers to, when it is file-scoped. Used as the
    /// dedup key against `LintResult::file` for parser diagnostics.
    pub file: Option<String>,
}

impl PipelineDiagnostic {
    pub fn new(source: String, message: String, severity: DiagnosticSeverity) -> Self {
        Self {
            source,
            message,
            severity,
            file: None,
        }
    }

    /// Attach the file this diagnostic refers to. Parser producers call this
    /// so `ScanReport` can dedup against `PARSE_` results per file.
    pub fn with_file(mut self, file: impl Into<String>) -> Self {
        self.file = Some(file.into());
        self
    }
}

/// Error types that can occur during pipeline execution.
#[derive(Debug, Clone)]
pub enum PipelineError {
    PathNotFound(String),
    InvalidPath(String),
    WorkspaceDiscovery(String),
    Analysis(String),
    Io(String),
}

impl std::fmt::Display for PipelineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PipelineError::PathNotFound(p) => write!(f, "path not found: {p}"),
            PipelineError::InvalidPath(p) => write!(f, "invalid path: {p}"),
            PipelineError::WorkspaceDiscovery(e) => write!(f, "workspace discovery failed: {e}"),
            PipelineError::Analysis(e) => write!(f, "analysis failed: {e}"),
            PipelineError::Io(e) => write!(f, "io error: {e}"),
        }
    }
}

impl std::error::Error for PipelineError {}

/// Results of the full analysis pipeline.
pub struct ScanReport {
    pub results: Vec<LintResult>,
    pub diagnostics: Vec<PipelineDiagnostic>,
    pub score: Option<Score>,
}

impl ScanReport {
    pub fn new(results: Vec<LintResult>, diagnostics: Vec<PipelineDiagnostic>) -> Self {
        let deduped = Self::dedup_parse_diagnostics(diagnostics, &results);
        Self {
            results,
            diagnostics: deduped,
            score: None,
        }
    }

    /// Dedup invariant: a parse failure already recorded as a `LintResult`
    /// with a `PARSE_`-prefixed code in `results` must not be re-recorded as
    /// a parser `PipelineDiagnostic` for the same file in `diagnostics`, or
    /// formatters double-count it in the total violation count. At the
    /// producer boundary, suppress the parser diagnostic when an equivalent
    /// `PARSE_` results entry exists for that file.
    fn dedup_parse_diagnostics(
        diagnostics: Vec<PipelineDiagnostic>,
        results: &[LintResult],
    ) -> Vec<PipelineDiagnostic> {
        let parse_files: HashSet<&str> = results
            .iter()
            .filter(|r| r.code.code().starts_with("PARSE_"))
            .map(|r| r.file.value())
            .collect();
        if parse_files.is_empty() {
            return diagnostics;
        }
        diagnostics
            .into_iter()
            .filter(|d| {
                let is_dup = d.source == "parser"
                    && d.file.as_deref().is_some_and(|f| parse_files.contains(f));
                !is_dup
            })
            .collect()
    }

    /// Return the number of violations (results with severity > INFO).
    pub fn violation_count(&self) -> usize {
        self.results
            .iter()
            .filter(|r| r.severity != Severity::INFO)
            .count()
    }

    /// Attach a score to the report.
    pub fn with_score(mut self, score: Score) -> Self {
        self.score = Some(score);
        self
    }
}
