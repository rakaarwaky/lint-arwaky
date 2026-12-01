// Unit tests for SurfaceRoleChecker — surfaces-layer role audit (AES406).
use role_rules_lint_arwaky::ISurfaceRoleProtocol;
use role_rules_lint_arwaky::capabilities_surface_role_auditor::SurfaceRoleChecker;
use shared_filesystem::taxonomy_filesystem_vo::FileEntry;

use shared_filesystem::taxonomy_filesystem_vo::{
    Language, ParseMetadata, RustMetadata, TypeScriptMetadata,
};
use std::path::PathBuf;

fn checker() -> SurfaceRoleChecker {
    SurfaceRoleChecker::new()
}

fn make_file(path: &str, lang: Language, content: &str) -> FileEntry {
    FileEntry {
        path: PathBuf::from(path),
        extension: match lang {
            Language::Rust => "rs",
            Language::Python => "py",
            _ => "ts",
        }
        .to_string(),
        language: lang,
        size: content.len() as u64,
        content: content.to_string(),
        parse_ok: false,
        parse_metadata: None,
    }
}

fn make_file_with_rust_meta(path: &str, meta: RustMetadata) -> FileEntry {
    FileEntry {
        path: PathBuf::from(path),
        extension: "rs".to_string(),
        language: Language::Rust,
        size: 100,
        content: String::new(),
        parse_ok: true,
        parse_metadata: Some(ParseMetadata::Rust(meta)),
    }
}

fn make_file_with_ts_meta(path: &str, meta: TypeScriptMetadata) -> FileEntry {
    FileEntry {
        path: PathBuf::from(path),
        extension: "ts".to_string(),
        language: Language::TypeScript,
        size: 100,
        content: String::new(),
        parse_ok: true,
        parse_metadata: Some(ParseMetadata::TypeScript(meta)),
    }
}

#[test]
fn construction_succeeds() {
    let _ = checker();
}

#[test]
fn fn_count_under_smart_limit_no_violation() {
    // `surface_something` has no tier suffix, so it is passive (limit 25).
    // 10 functions is under 25.
    let content = (0..10)
        .map(|i| format!("fn func_{}() {{}}", i))
        .collect::<Vec<_>>()
        .join("\n");
    let f = make_file("src/surface_something.rs", Language::Rust, &content);
    let mut v = Vec::new();
    checker().check_fn_count_limit(&f, &mut v);
    assert!(
        v.is_empty(),
        "10 functions should be under the passive limit of 25"
    );
}

#[test]
fn fn_count_over_passive_limit_flagged() {
    // 51 functions in an unknown-suffix file → passive → limit 50 → violation.
    let content = (0..51)
        .map(|i| format!("fn func_{}() {{}}", i))
        .collect::<Vec<_>>()
        .join("\n");
    let f = make_file("src/surface_something.rs", Language::Rust, &content);
    let mut v = Vec::new();
    checker().check_fn_count_limit(&f, &mut v);
    assert_eq!(
        v.len(),
        1,
        "51 functions in a passive-tier file should flag AES406 exactly once"
    );
    assert_eq!(v[0].code.code(), "AES406");
    assert_eq!(v[0].violation_name.as_str(), "SURFACE_FN_COUNT");
}

#[test]
fn fn_count_over_passive_limit_metadata_flagged() {
    let meta = RustMetadata {
        function_definitions: (0..51)
            .map(|i| shared_filesystem::taxonomy_filesystem_vo::RustFnItem {
                name: format!("func_{}", i),
                has_body: true,
            })
            .collect(),
        ..Default::default()
    };
    // `_layout` is passive. 51 > 50.
    let f = make_file_with_rust_meta("src/surface_palette_layout.rs", meta);
    let mut v = Vec::new();
    checker().check_fn_count_limit(&f, &mut v);
    assert_eq!(
        v.len(),
        1,
        "51 functions in a passive-tier file (via AST) should flag AES406 exactly once"
    );
    assert_eq!(v[0].violation_name.as_str(), "SURFACE_FN_COUNT");
}

#[test]
fn smart_surface_exempt_from_passive_checks() {
    // Smart surfaces (suffix _command, _controller, _page) are exempt from
    // passive control-flow checks — but the fn-count check still applies.
    let mut content = String::new();
    for i in 0..5 {
        content.push_str(&format!("if condition_{} {{}}\n", i));
    }
    let f = make_file("src/surface_my_command.rs", Language::Rust, &content);
    let mut v = Vec::new();
    checker().check_smart_surface(&f, &mut v);
    assert!(
        v.is_empty(),
        "smart surface should be exempt from passive control flow checks"
    );
}

#[test]
fn passive_surface_control_flow_flagged_fallback() {
    // "my_view" is a passive surface suffix — excess control flow is flagged.
    let mut content = String::new();
    for i in 0..51 {
        content.push_str(&format!("if condition_{} {{}}\n", i));
    }
    let f = make_file("src/surface_my_view.rs", Language::Rust, &content);
    let mut v = Vec::new();
    checker().check_passive_surface(&f, &mut v);
    assert_eq!(
        v.len(),
        1,
        "excess control flow in passive surface should produce one finding"
    );
    assert_eq!(v[0].code.code(), "AES406");
    assert_eq!(v[0].violation_name.as_str(), "SURFACE_CONTROL_FLOW");
}

#[test]
fn fn_count_python_over_passive_limit_flagged() {
    // 51 def in an unknown-suffix file → passive → limit 50 → violation.
    let content = (0..51)
        .map(|i| format!("def func_{}(): pass", i))
        .collect::<Vec<_>>()
        .join("\n");
    let f = make_file("src/surface_something.py", Language::Python, &content);
    let mut v = Vec::new();
    checker().check_fn_count_limit(&f, &mut v);
    assert_eq!(
        v.len(),
        1,
        "51 functions in a passive-tier Python surface should flag AES406 exactly once"
    );
    assert_eq!(v[0].violation_name.as_str(), "SURFACE_FN_COUNT");
}

#[test]
fn fn_count_python_under_utility_limit_no_violation() {
    // `_action` is utility (limit 25). 20 functions stays clean.
    let content = (0..20)
        .map(|i| format!("def func_{}(): pass", i))
        .collect::<Vec<_>>()
        .join("\n");
    let f = make_file("src/surface_check_action.py", Language::Python, &content);
    let mut v = Vec::new();
    checker().check_fn_count_limit(&f, &mut v);
    assert!(
        v.is_empty(),
        "20 functions in a utility-tier Python surface should be clean"
    );
}

#[test]
fn fn_count_typescript_metadata_passive_51_flagged() {
    let meta = TypeScriptMetadata {
        function_definitions: (0..51)
            .map(|i| shared_filesystem::taxonomy_filesystem_vo::TSFnItem {
                name: format!("func_{}", i),
                has_body: true,
            })
            .collect(),
        ..Default::default()
    };
    // `_view` is passive. 51 > 50.
    let f = make_file_with_ts_meta("src/surface_dashboard_view.ts", meta);
    let mut v = Vec::new();
    checker().check_fn_count_limit(&f, &mut v);
    assert_eq!(
        v.len(),
        1,
        "51 functions in a passive-tier TS surface (via AST) should flag AES406 exactly once"
    );
    assert_eq!(v[0].violation_name.as_str(), "SURFACE_FN_COUNT");
}

#[test]
fn fn_count_typescript_smart_exempt_no_violation_at_30() {
    // FRD: smart surfaces are subject to no checks. 30 functions in a
    // smart-tier file stays clean regardless of the fn-count limit — the
    // orchestrator skips check_fn_count_limit for the smart tier entirely.
    let meta = TypeScriptMetadata {
        function_definitions: (0..30)
            .map(|i| shared_filesystem::taxonomy_filesystem_vo::TSFnItem {
                name: format!("func_{}", i),
                has_body: true,
            })
            .collect(),
        ..Default::default()
    };
    let f = make_file_with_ts_meta("src/surface_ci_command.ts", meta);
    let mut v = Vec::new();
    checker().check_smart_surface(&f, &mut v);
    assert!(
        v.is_empty(),
        "smart surfaces are exempt from all checks (FRD FR-RoleRules-007)"
    );
}

#[test]
fn fn_count_passive_26_functions_now_clean() {
    // MAX_FN_COUNT_PASSIVE is 50; 26 functions in a passive-tier file is clean.
    let meta = RustMetadata {
        function_definitions: (0..26)
            .map(|i| shared_filesystem::taxonomy_filesystem_vo::RustFnItem {
                name: format!("func_{}", i),
                has_body: true,
            })
            .collect(),
        ..Default::default()
    };
    let f = make_file_with_rust_meta("src/surface_palette_layout.rs", meta);
    let mut v = Vec::new();
    checker().check_fn_count_limit(&f, &mut v);
    assert!(
        v.is_empty(),
        "26 functions is under the passive limit of 50"
    );
}

#[test]
fn fn_count_passive_51_functions_flagged() {
    // 51 functions exceeds the passive limit of 50 → AES406, one finding
    // named SURFACE_FN_COUNT.
    let meta = RustMetadata {
        function_definitions: (0..51)
            .map(|i| shared_filesystem::taxonomy_filesystem_vo::RustFnItem {
                name: format!("func_{}", i),
                has_body: true,
            })
            .collect(),
        ..Default::default()
    };
    let f = make_file_with_rust_meta("src/surface_palette_layout.rs", meta);
    let mut v = Vec::new();
    checker().check_fn_count_limit(&f, &mut v);
    assert_eq!(v.len(), 1, "one fn-count finding per file");
    assert_eq!(v[0].code.code(), "AES406");
    assert_eq!(v[0].violation_name.as_str(), "SURFACE_FN_COUNT");
}

// ── Tier classification sanity ─────────────────────────────

#[test]
fn tier_classification_for_router_is_utility() {
    use role_rules_lint_arwaky::taxonomy_role_rules_vo::{SurfaceTier, classify_surface_tier};
    assert_eq!(
        classify_surface_tier("surface_x_router"),
        SurfaceTier::Utility
    );
}

#[test]
fn tier_classification_for_entry_is_not_smart() {
    // `_entry` is not a surface suffix — it classifies as passive by fallback.
    // It is still legal only via AES102 (root layer); no tier limit applies here
    // because an AES102 violation would have already been reported.
    use role_rules_lint_arwaky::taxonomy_role_rules_vo::{SurfaceTier, classify_surface_tier};
    assert_eq!(
        classify_surface_tier("surface_x_entry"),
        SurfaceTier::Passive
    );
}

// ── Surface logic bypass checks ───────────────────────────

#[test]
fn surface_calling_lint_path_flagged() {
    let content = "fn handle() {\n    lint_path(\"some/path\");\n}";
    let f = make_file("src/surface_dashboard_view.rs", Language::Rust, content);
    let mut v = Vec::new();
    checker().check_passive_surface(&f, &mut v);
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].code.code(), "AES406");
    assert_eq!(v[0].violation_name.as_str(), "SURFACE_LOGIC_BYPASS");
}

#[test]
fn surface_calling_walk_rs_files_flagged() {
    let content = "fn handle() {\n    walk_rs_files(\"dir\");\n}";
    let f = make_file("src/surface_dashboard_action.rs", Language::Rust, content);
    let mut v = Vec::new();
    checker().check_utility_surface(&f, &mut v);
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].code.code(), "AES406");
    assert_eq!(v[0].violation_name.as_str(), "SURFACE_LOGIC_BYPASS");
}

#[test]
fn surface_calling_compute_score_not_flagged() {
    // compute_score is a stateless utility, not domain logic that requires aggregate routing
    let content =
        "fn handle() {\n    compute_score(&results);\n    contains_critical_severity(&results);\n}";
    let f = make_file("src/surface_ci_action.rs", Language::Rust, content);
    let mut v = Vec::new();
    checker().check_utility_surface(&f, &mut v);
    assert!(
        v.is_empty(),
        "utility functions compute_score and contains_critical_severity must not trigger AES406"
    );
}

#[test]
fn surface_comments_and_strings_not_flagged() {
    let content = "// lint_path(\"some/path\");\nlet msg = \"lint_path(\";";
    let f = make_file("src/surface_dashboard_view.rs", Language::Rust, content);
    let mut v = Vec::new();
    checker().check_passive_surface(&f, &mut v);
    assert!(v.is_empty(), "comments and strings must not trigger AES406");
}
