// Unit tests for MandatoryDefinitionChecker — AES303 mandatory class definition.
use quality_rules_lint_arwaky::capabilities_dead_inheritance_checker::DeadInheritanceChecker;
use quality_rules_lint_arwaky::capabilities_mandatory_definition_checker::MandatoryDefinitionChecker;
use quality_rules_lint_arwaky::{
    CodeAnalysisRuleVO, IDeadInheritanceProtocol, IMandatoryClassProtocol,
};
use shared::{BooleanVO, LayerDefinition};

fn class_checker() -> MandatoryDefinitionChecker {
    MandatoryDefinitionChecker::new()
}

fn dead_checker() -> DeadInheritanceChecker {
    DeadInheritanceChecker::new()
}

fn def_with_mandatory(enabled: bool) -> LayerDefinition {
    LayerDefinition {
        code_analysis: CodeAnalysisRuleVO {
            mandatory_class_definition: BooleanVO::new(enabled),
            ..Default::default()
        },
        ..Default::default()
    }
}

// ── IMandatoryClassProtocol tests ──

#[test]
fn construction_succeeds_class_checker() {
    let _ = class_checker();
}

#[test]
fn construction_succeeds_dead_checker() {
    let _ = dead_checker();
}

#[test]
fn file_with_struct_no_violation() {
    let mut violations = Vec::new();
    let def = def_with_mandatory(true);
    let content = "pub struct Foo {\n    pub bar: i32,\n}\n";
    class_checker().check_mandatory_class_definition(
        "src/lib.rs",
        Some(&def),
        content,
        "capabilities",
        &mut violations,
    );
    assert!(violations.is_empty());
}

#[test]
fn file_without_definition_produces_violation() {
    let mut violations = Vec::new();
    let def = def_with_mandatory(true);
    let content = "let x = 1;\nprintln!(\"hello\");\n";
    class_checker().check_mandatory_class_definition(
        "src/util.rs",
        Some(&def),
        content,
        "capabilities",
        &mut violations,
    );
    assert_eq!(violations.len(), 1);
    assert!(violations[0].code.code().contains("AES303"));
}

#[test]
fn barrel_file_skipped() {
    let mut violations = Vec::new();
    let def = def_with_mandatory(true);
    let content = "";
    class_checker().check_mandatory_class_definition(
        "src/mod.rs",
        Some(&def),
        content,
        "capabilities",
        &mut violations,
    );
    assert!(violations.is_empty());
}

#[test]
fn file_with_trait_no_violation() {
    let mut violations = Vec::new();
    let def = def_with_mandatory(true);
    let content = "pub trait Foo {\n    fn bar(&self);\n}\n";
    class_checker().check_mandatory_class_definition(
        "src/contract.rs",
        Some(&def),
        content,
        "capabilities",
        &mut violations,
    );
    assert!(violations.is_empty());
}

// New: AES303 is skipped for the utility layer (no type required)
#[test]
fn utility_layer_without_definition_is_skipped() {
    let mut violations = Vec::new();
    let def = def_with_mandatory(true);
    let content = "let x = 1;\nfn helper() {}\n";
    class_checker().check_mandatory_class_definition(
        "src/utility/my_util.rs",
        Some(&def),
        content,
        "utility",
        &mut violations,
    );
    // AES303/MANDATORY_DEFINITION suppressed: utility layer does not carry a top-level type.
    assert!(violations.is_empty());
}

// New: AES303 is skipped for the utility layer even when a type IS declared (skip wins regardless of content)
#[test]
fn utility_layer_with_definition_is_skipped() {
    let mut violations = Vec::new();
    let def = def_with_mandatory(true);
    let content = "pub struct Foo {\n    pub bar: i32,\n}\n";
    class_checker().check_mandatory_class_definition(
        "src/utility/my_util.rs",
        Some(&def),
        content,
        "utility",
        &mut violations,
    );
    // AES303/MANDATORY_DEFINITION suppressed: utility layer does not carry a top-level type.
    assert!(violations.is_empty());
}

// New: AES303 is skipped for the surface layer (no type required)
#[test]
fn surface_layer_without_definition_is_skipped() {
    let mut violations = Vec::new();
    let def = def_with_mandatory(true);
    let content = "let x = 1;\nfn helper() {}\n";
    class_checker().check_mandatory_class_definition(
        "src/surface/my_controller.rs",
        Some(&def),
        content,
        "surface",
        &mut violations,
    );
    // AES303/MANDATORY_DEFINITION suppressed: surface layer is a function dispatcher.
    assert!(violations.is_empty());
}

// New: AES303 is skipped for the surface layer even when a type IS declared (skip wins regardless of content)
#[test]
fn surface_layer_with_definition_is_skipped() {
    let mut violations = Vec::new();
    let def = def_with_mandatory(true);
    let content = "pub struct Bar {\n    pub id: u64,\n}\n";
    class_checker().check_mandatory_class_definition(
        "src/surface/my_controller.rs",
        Some(&def),
        content,
        "surface",
        &mut violations,
    );
    // AES303/MANDATORY_DEFINITION suppressed: surface layer is a function dispatcher.
    assert!(violations.is_empty());
}

// ── IDeadInheritanceProtocol tests ──

#[test]
fn unit_struct_without_impl_produces_violation() {
    let mut violations = Vec::new();
    let content = "struct Foo;\n";
    dead_checker().check_dead_inheritance("src/lib.rs", content, &mut violations);
    assert_eq!(violations.len(), 1);
    assert!(violations[0].message.value.contains("Unit struct"));
}

#[test]
fn unit_struct_with_impl_no_violation() {
    let mut violations = Vec::new();
    let content = "struct Foo;\n\nimpl Foo {\n    fn new() -> Self { Foo }\n}\n";
    dead_checker().check_dead_inheritance("src/lib.rs", content, &mut violations);
    assert!(violations.is_empty());
}

#[test]
fn unit_struct_with_derive_no_violation() {
    let mut violations = Vec::new();
    let content = "#[derive(Debug)]\nstruct Foo;\n";
    dead_checker().check_dead_inheritance("src/lib.rs", content, &mut violations);
    assert!(violations.is_empty());
}

#[test]
fn python_empty_class_produces_violation() {
    let mut violations = Vec::new();
    let content = "class Foo:\n    pass\n";
    dead_checker().check_dead_inheritance("src/lib.py", content, &mut violations);
    assert_eq!(violations.len(), 1);
    assert!(violations[0].message.value.contains("Empty Python class"));
}

#[test]
fn python_class_with_body_no_violation() {
    let mut violations = Vec::new();
    let content = "class Foo:\n    x = 1\n";
    dead_checker().check_dead_inheritance("src/lib.py", content, &mut violations);
    assert!(violations.is_empty());
}

#[test]
fn python_abstract_class_skipped() {
    let mut violations = Vec::new();
    let content = "class Foo(ABC):\n    pass\n";
    dead_checker().check_dead_inheritance("src/lib.py", content, &mut violations);
    assert!(violations.is_empty());
}

#[test]
fn js_empty_class_produces_violation() {
    let mut violations = Vec::new();
    let content = "class Foo {}\n";
    dead_checker().check_dead_inheritance("src/lib.ts", content, &mut violations);
    assert_eq!(violations.len(), 1);
}

#[test]
fn cfg_test_block_skipped() {
    let mut violations = Vec::new();
    let content = "#[cfg(test)]\nmod tests {\n    struct Foo;\n}\n";
    dead_checker().check_dead_inheritance("src/lib.rs", content, &mut violations);
    assert!(violations.is_empty());
}
