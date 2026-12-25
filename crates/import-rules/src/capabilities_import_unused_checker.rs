// PURPOSE: UnusedImportRuleChecker — AES203: detect unused imports.
// V2: Cross-file trait usage analysis using implemented_traits_map.
// When a trait import appears unused, checks if any type used in the file
// implements that trait anywhere in the project (needed for method dispatch).

use crate::contract_import_protocol::IUnusedImportProtocol;
use crate::taxonomy_import_rules_constant::AES203_RULE_CODE;
use crate::taxonomy_import_rules_error::ImportError;
use crate::utility_import_resolver;
use crate::utility_import_symbol_extractor;
use filesystem::taxonomy_filesystem_vo::ImportEntry;
use shared::LintResult;
use shared::{FilePath, LintMessage, Severity, SymbolName};
use std::collections::HashMap;

// ─── Block 1: Module Declaration ────────────────────────────

pub struct UnusedImportRuleChecker;

impl Default for UnusedImportRuleChecker {
    fn default() -> Self {
        Self::new()
    }
}

impl UnusedImportRuleChecker {
    pub fn new() -> Self {
        Self
    }
}

// ─── Block 2: Module Contract ────────────────

impl IUnusedImportProtocol for UnusedImportRuleChecker {
    fn find_unused_imports(
        &self,
        path: &FilePath,
        content: &str,
        import_entries: &[ImportEntry],
        used_identifiers: &[SymbolName],
    ) -> Result<Vec<LintMessage>, ImportError> {
        if utility_import_resolver::is_barrel_file(&path.basename()) {
            return Ok(Vec::new());
        }
        let unused =
            self.unused_alias_names(path.value(), content, import_entries, used_identifiers);
        Ok(unused.into_iter().map(LintMessage::new).collect())
    }

    fn check_unused_imports(
        &self,
        file: &str,
        content: &str,
        import_entries: &[ImportEntry],
        used_identifiers: &[SymbolName],
        implemented_traits: &HashMap<String, Vec<String>>,
    ) -> Result<Vec<LintResult>, ImportError> {
        let basename = std::path::Path::new(file)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");
        if utility_import_resolver::is_barrel_file(basename) {
            return Ok(Vec::new());
        }
        Ok(self.check_unused_imports_internal(
            file,
            content,
            import_entries,
            used_identifiers,
            implemented_traits,
        ))
    }
}

// ─── Block 3: Module Helpers ────────────

impl UnusedImportRuleChecker {
    /// Names the imported aliases that are neither used in the file nor
    /// re-exported by it.
    fn unused_alias_names(
        &self,
        path: &str,
        content: &str,
        import_entries: &[ImportEntry],
        used_identifiers: &[SymbolName],
    ) -> Vec<String> {
        let imported_aliases =
            utility_import_symbol_extractor::extract_imported_aliases_from_entries(import_entries);
        let exported_symbols =
            utility_import_symbol_extractor::extract_exported_symbols_from_entries(import_entries);
        let used_symbols = utility_import_symbol_extractor::extract_used_symbols(
            path,
            content,
            &imported_aliases,
            used_identifiers,
        );
        let mut unused: Vec<String> = Vec::new();
        for alias in imported_aliases.keys() {
            let alias_str = alias.value();
            if crate::utility_import_resolver::is_future_import(content, alias_str) {
                continue;
            }
            if !used_symbols.contains(alias) && !exported_symbols.contains(alias) {
                unused.push(alias_str.to_string());
            }
        }
        unused
    }

    /// The per-file AES203 pipeline: an alias is reported only when it is
    /// unused, not re-exported, not needed for method dispatch, and not a
    /// known trait pattern.
    fn check_unused_imports_internal(
        &self,
        file: &str,
        content: &str,
        import_entries: &[ImportEntry],
        used_identifiers: &[SymbolName],
        implemented_traits: &HashMap<String, Vec<String>>,
    ) -> Vec<LintResult> {
        let imported_aliases =
            utility_import_symbol_extractor::extract_imported_aliases_from_entries(import_entries);
        let exported_symbols =
            utility_import_symbol_extractor::extract_exported_symbols_from_entries(import_entries);
        let used_symbols = utility_import_symbol_extractor::extract_used_symbols(
            file,
            content,
            &imported_aliases,
            used_identifiers,
        );
        let mut violations = Vec::new();
        for alias in imported_aliases.keys() {
            let alias_str = alias.value();
            if crate::utility_import_resolver::is_future_import(content, alias_str) {
                continue;
            }
            if used_symbols.contains(alias) || exported_symbols.contains(alias) {
                continue;
            }
            // Cross-file trait usage detection: if the trait is implemented for
            // any type used in this file, the import is needed for method
            // dispatch (not truly unused).
            if is_trait_used_for_method_dispatch(alias_str, implemented_traits, used_identifiers) {
                continue;
            }
            // Fallback: well-known trait patterns.
            if let Some(raw_path) = imported_aliases.get(alias) {
                let rp = raw_path.value();
                if is_known_trait_pattern(rp, alias_str) {
                    continue;
                }
            }
            let ast_line = utility_import_resolver::find_import_line_number(content, alias_str)
                .value() as usize;
            violations.push(LintResult::new_arch_with_name(
                file,
                ast_line,
                AES203_RULE_CODE,
                Severity::MEDIUM,
                format!(
                    "Import '{}' is never referenced outside the import statement.",
                    alias_str
                ),
                "UNUSED_IMPORT",
                "Unused imports clutter the codebase and hide real dependencies.",
                "Remove the unused import.",
            ));
        }
        violations
    }
}

/// Check if a trait import is used for method dispatch.
///
/// In Rust, importing a trait is required for calling its methods via
/// method dispatch (even without explicitly naming the trait). Tree-sitter
/// AST doesn't see the implicit trait usage at call sites, so these
/// imports appear "unused" but are semantically necessary.
///
/// This function uses the cross-file `implemented_traits` map to check:
/// 1. Is the trait name found in the project's impl blocks?
/// 2. Does any type that implements this trait appear in the file's used identifiers?
///
/// If both conditions are true, the import is needed for method dispatch.
///
/// B-6a test seam: `pub` (with `#[doc(hidden)]`) only so cross-crate unit
/// tests can drive the dispatch check; production traffic stays inside this
/// module.
#[doc(hidden)]
pub fn is_trait_used_for_method_dispatch(
    trait_alias: &str,
    implemented_traits: &HashMap<String, Vec<String>>,
    used_identifiers: &[SymbolName],
) -> bool {
    // Find trait implementations — check both short name and full paths
    let implementing_types: Option<&Vec<String>> =
        implemented_traits.get(trait_alias).or_else(|| {
            // Try matching the last segment of the alias
            let last_segment = trait_alias.rsplit("::").next()?;
            implemented_traits.get(last_segment)
        });
    let types = match implementing_types {
        Some(t) => t,
        None => return false,
    };
    // Check if any type that implements this trait is used in the file
    let id_set: std::collections::HashSet<&str> =
        used_identifiers.iter().map(|s| s.value()).collect();
    types.iter().any(|t| id_set.contains(t.as_str()))
}

/// Covers std library traits, async_trait, common naming patterns,
/// and AES contract protocol naming conventions.
///
/// B-6a test seam: `pub` (with `#[doc(hidden)]`) only so cross-crate unit
/// tests can drive the pattern check; production traffic stays inside this
/// module.
#[doc(hidden)]
pub fn is_known_trait_pattern(raw_path: &str, alias_str: &str) -> bool {
    // AES naming convention: suffix-based only (not substring).
    if raw_path.ends_with("::protocol")
        || raw_path.ends_with("::aggregate")
        || alias_str.ends_with("Protocol")
        || alias_str.ends_with("Aggregate")
    {
        return true;
    }
    // Well-known Rust trait paths.
    if raw_path.contains("prelude")
        || raw_path.contains("async_trait")
        || raw_path.contains("visit::Visit")
        || raw_path.ends_with("::io::Read")
        || raw_path.ends_with("::io::Seek")
        || raw_path.ends_with("::io::Write")
        || raw_path.ends_with("::io::BufRead")
        || raw_path.ends_with("::io::IsTerminal")
        || raw_path.ends_with("::fmt::Display")
        || raw_path.ends_with("::fmt::Debug")
        || raw_path.ends_with("::fmt::From")
        || raw_path.ends_with("::fmt::Into")
        || raw_path.ends_with("::clone::Clone")
        || raw_path.ends_with("::cmp::PartialEq")
        || raw_path.ends_with("::cmp::PartialOrd")
        || raw_path.ends_with("::cmp::Ord")
        || raw_path.ends_with("::cmp::Eq")
        || raw_path.ends_with("::ops::Add")
        || raw_path.ends_with("::ops::Deref")
        || raw_path.ends_with("::str::FromStr")
        || raw_path.ends_with("::str::ToString")
    {
        return true;
    }
    // Common trait suffix patterns.
    if alias_str.ends_with("Ext")
        || alias_str.ends_with("Iterator")
        || alias_str.ends_with("Stream")
        || alias_str == "Write"
    {
        return true;
    }
    false
}
