// Unit tests for UnusedImportRuleChecker — AES203 unused import detection.
use filesystem::taxonomy_filesystem_vo::{ImportEntry, ImportType, Language};
use import_rules_lint_arwaky::IUnusedImportProtocol;
use import_rules_lint_arwaky::capabilities_import_unused_checker::UnusedImportRuleChecker;
use shared::SymbolName;
use std::collections::HashMap;
use std::path::PathBuf;

fn checker() -> UnusedImportRuleChecker {
    UnusedImportRuleChecker::new()
}

fn no_traits() -> HashMap<String, Vec<String>> {
    HashMap::new()
}

/// Build a simple ImportEntry for a Rust `use` statement.
fn rust_use(path: &str) -> ImportEntry {
    ImportEntry {
        source_file: PathBuf::new(),
        raw_path: path.to_string(),
        resolved_path: None,
        import_type: ImportType::Use,
        language: Language::Rust,
        is_dynamic: false,
        is_resolved: false,
        symbols: Vec::new(),
        is_reexport: false,
        is_wildcard: false,
        line: 0,
    }
}

#[test]
fn detects_unused_rust_import() {
    let checker = checker();
    let content = r#"use std::collections::HashMap;

fn main() {
    println!("hello");
}
"#;
    let imports = vec![rust_use("std::collections::HashMap")];
    let result = checker
        .check_unused_imports("/tmp/test/src/app.rs", content, &imports, &[], &no_traits())
        .unwrap();
    assert!(!result.is_empty(), "Should detect unused HashMap import");
    assert_eq!(result[0].code.code(), "AES203");
    assert!(
        result[0].message.value.contains("HashMap"),
        "Violation message should mention HashMap, got: {}",
        result[0].message
    );
}

#[test]
fn no_violation_when_import_is_used() {
    let checker = checker();
    let content = r#"use std::collections::HashMap;

fn main() {
    let _map = HashMap::new();
}
"#;
    let imports = vec![rust_use("std::collections::HashMap")];
    let result = checker
        .check_unused_imports(
            "/tmp/test/src/app.rs",
            content,
            &imports,
            &[SymbolName::new("HashMap")],
            &no_traits(),
        )
        .unwrap();
    assert!(
        result.is_empty(),
        "Used import should produce no violations, got {}",
        result.len()
    );
}

#[test]
fn no_violation_for_barrel_files() {
    let checker = checker();
    let content = "use something::unused;\n";
    let imports = vec![rust_use("something::unused")];
    let result_lib = checker
        .check_unused_imports("/tmp/test/src/lib.rs", content, &imports, &[], &no_traits())
        .unwrap();
    let result_mod = checker
        .check_unused_imports("/tmp/test/src/mod.rs", content, &imports, &[], &no_traits())
        .unwrap();
    assert!(result_lib.is_empty(), "lib.rs should be skipped");
    assert!(result_mod.is_empty(), "mod.rs should be skipped");
}

#[test]
fn no_violation_for_empty_content() {
    let checker = checker();
    let result = checker
        .check_unused_imports("/tmp/test/src/file.rs", "", &[], &[], &no_traits())
        .unwrap();
    assert!(
        result.is_empty(),
        "Empty content should produce no violations"
    );
}

#[test]
fn detects_multiple_unused_imports() {
    let checker = checker();
    let content = r#"use std::collections::HashMap;
use std::collections::BTreeMap;
use std::io::Read;

fn main() {
    println!("no imports used");
}
"#;
    let imports = vec![
        rust_use("std::collections::HashMap"),
        rust_use("std::collections::BTreeMap"),
        rust_use("std::io::Read"),
    ];
    let result = checker
        .check_unused_imports(
            "/tmp/test/src/multi.rs",
            content,
            &imports,
            &[],
            &no_traits(),
        )
        .unwrap();
    // At least HashMap and BTreeMap should be flagged (Read is a trait — may be skipped)
    assert!(
        result.len() >= 2,
        "Should detect at least 2 unused imports, got {}",
        result.len()
    );
}

// ── Migrated from inline #[cfg(test)] in capabilities_import_unused_checker.rs ──

use import_rules_lint_arwaky::capabilities_import_unused_checker::{
    is_known_trait_pattern, is_trait_used_for_method_dispatch,
};

#[test]
fn trait_used_for_method_dispatch_detected() {
    let mut traits = HashMap::new();
    traits.insert(
        "CalculatorProtocol".to_string(),
        vec!["Calculator".to_string()],
    );
    let used_ids = vec![SymbolName::new("Calculator"), SymbolName::new("main")];
    assert!(is_trait_used_for_method_dispatch(
        "CalculatorProtocol",
        &traits,
        &used_ids,
    ));
}

#[test]
fn trait_not_used_for_method_dispatch() {
    let mut traits = HashMap::new();
    traits.insert(
        "CalculatorProtocol".to_string(),
        vec!["Calculator".to_string()],
    );
    let used_ids = vec![SymbolName::new("SomeOtherType")];
    assert!(!is_trait_used_for_method_dispatch(
        "CalculatorProtocol",
        &traits,
        &used_ids,
    ));
}

#[test]
fn trait_not_in_project_not_dispatch() {
    let traits: HashMap<String, Vec<String>> = HashMap::new();
    let used_ids = vec![SymbolName::new("Foo")];
    assert!(!is_trait_used_for_method_dispatch(
        "Foo", &traits, &used_ids
    ));
}

#[test]
fn known_trait_pattern_std_prelude() {
    assert!(is_known_trait_pattern("std::prelude::v1::*", "*"));
    assert!(is_known_trait_pattern(
        r#"async_trait::async_trait"#,
        "async_trait"
    ));
    assert!(is_known_trait_pattern(r#"std::fmt::Display"#, "Display"));
    assert!(is_known_trait_pattern(r#"std::fmt::Debug"#, "Debug"));
    assert!(is_known_trait_pattern(r#"std::clone::Clone"#, "Clone"));
    assert!(is_known_trait_pattern(
        r#"std::cmp::PartialEq"#,
        "PartialEq"
    ));
    assert!(is_known_trait_pattern(r#"std::io::Write"#, "Write"));
    assert!(is_known_trait_pattern(r#"std::io::Read"#, "Read"));
    assert!(is_known_trait_pattern(r#"std::io::Seek"#, "Seek"));
    assert!(is_known_trait_pattern(
        r#"std::io::IsTerminal"#,
        "IsTerminal"
    ));
    assert!(!is_known_trait_pattern(
        r#"std::io::NotATrait"#,
        "NotATrait"
    ));
}

#[test]
fn known_trait_pattern_suffix() {
    assert!(is_known_trait_pattern(r#"foo::BarExt"#, "BarExt"));
    assert!(is_known_trait_pattern(r#"foo::Stream"#, "Stream"));
    assert!(!is_known_trait_pattern(r#"foo::MyTrait"#, "MyTrait"));
}

#[test]
fn end_to_end_is_terminal_no_violation() {
    let checker = checker();
    let content = "use std::io::IsTerminal;";
    let imports = vec![rust_use("std::io::IsTerminal")];
    let result = checker
        .check_unused_imports(
            "/tmp/test/src/main.rs",
            content,
            &imports,
            &[],
            &HashMap::new(),
        )
        .expect("check_unused_imports should succeed");
    assert!(result.is_empty());
}

#[test]
fn aliased_is_terminal_no_violation() {
    let checker = checker();
    let content = "use std::io::IsTerminal as Term;";
    let imports = vec![rust_use("std::io::IsTerminal")];
    let used_ids = vec![SymbolName::new("Term")];
    let result = checker
        .check_unused_imports(
            "/tmp/test/src/main.rs",
            content,
            &imports,
            &used_ids,
            &HashMap::new(),
        )
        .expect("check_unused_imports should succeed");
    assert!(result.is_empty());
}

#[test]
fn fully_qualified_is_terminal_no_violation() {
    let checker = checker();
    let content = "use ::std::io::IsTerminal;";
    let imports = vec![rust_use("::std::io::IsTerminal")];
    let used_ids = vec![SymbolName::new("IsTerminal")];
    let result = checker
        .check_unused_imports(
            "/tmp/test/src/main.rs",
            content,
            &imports,
            &used_ids,
            &HashMap::new(),
        )
        .expect("check_unused_imports should succeed");
    assert!(result.is_empty());
}
