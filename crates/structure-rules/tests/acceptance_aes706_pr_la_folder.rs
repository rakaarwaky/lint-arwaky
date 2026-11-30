// PURPOSE: acceptance test for AES706 — PR-<segment> id to crate folder presence.
//
// Every crate folder's FRD.md carries FR ids whose feature prefix matches the
// folder name. Every PR-<segment>-NNN heading must name an existing crate
// folder, and every feature crate folder must be named by at least one
// PR-<segment> heading (the project picks the segment: `LA`, `PSD`, `CALC`,
// …). A mismatch fires AES706 so the linter enforces the 1:1 presence
// contract between spec ids and crate folders.
use shared_structure_rules::taxonomy_structure_rules_request::StructureRequest;
use shared_structure_rules::taxonomy_structure_rules_response::StructureResponse;
use structure_rules_lint_arwaky::root_structure_rules_container::RootStructureRulesContainer;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// Write *contents* as a file at *path*, creating parent dirs.
fn write(path: &Path, contents: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("fixture parent dir must be creatable");
    }
    fs::write(path, contents).expect("fixture file must be writable");
}

/// Audit *root* through the public aggregate and return the findings.
fn audit(root: &Path) -> Vec<(String, String, String)> {
    let aggregate = RootStructureRulesContainer::orchestrator();
    match aggregate.execute(StructureRequest::audit_all(root)) {
        StructureResponse::Findings { findings } => findings
            .into_iter()
            .map(|f| (f.code, f.violation_type, f.file))
            .collect(),
    }
}

/// The AES706 findings that answer the `PR-<segment>` id ↔ folder mapping,
/// excluding the FRD-side findings (`pr_missing_frd`, `pr_fr_id_mismatch`):
/// the mapping tests below plant folders without FRD.md on purpose.
fn mapping_findings(findings: &[(String, String, String)]) -> Vec<(String, String, String)> {
    findings
        .iter()
        .filter(|(code, violation, _)| {
            code == "AES706"
                && (violation == "pr_id_mismatch"
                    || violation == "pr_folder_without_pr_id")
        })
        .cloned()
        .collect()
}

/// A conforming workspace: one crate folder with a matching FRD and a PRD that
/// maps PR-LA-001 to `filesystem`.
fn write_conforming_workspace(root: &Path) {
    fs::create_dir_all(root.join("crates/filesystem")).unwrap();
    write(
        &root.join("crates/filesystem/src/agent_filesystem_orchestrator.rs"),
        "//! filesystem orchestrator\n",
    );
    write(
        &root.join("crates/filesystem/FRD.md"),
        "# FRD — filesystem\n\n## Functional Requirements\n\n### FR-Filesystem-001\n",
    );
    write(
        &root.join("PRD.md"),
        "# PRD\n\n### PR-LA-001: Filesystem scanning\n",
    );
    write(&root.join("ROADMAP.md"), "# ROADMAP\n\n### PR-LA-001\n");
}

/// A workspace with every AES706 defect at once.
fn write_faulty_workspace(root: &Path) {
    // PR-LA-001 names `filesystem`, but no crates/filesystem exists.
    write(
        &root.join("PRD.md"),
        "# PRD\n\n### PR-LA-001: Multi-language scanning\n",
    );
    write(&root.join("ROADMAP.md"), "# ROADMAP\n\n### PR-LA-001\n");

    // A crate folder whose FRD carries a wrong-prefix FR id.
    fs::create_dir_all(root.join("crates/filesystem/src")).unwrap();
    write(
        &root.join("crates/filesystem/src/agent_filesystem_orchestrator.rs"),
        "//! filesystem orchestrator\n",
    );
    write(
        &root.join("crates/filesystem/FRD.md"),
        "# FRD — filesystem\n\n### FR-005B\n",
    );

    // A crate folder with no FRD at all.
    fs::create_dir_all(root.join("crates/auto-fix/src")).unwrap();
    write(
        &root.join("crates/auto-fix/src/agent_auto_fix_orchestrator.rs"),
        "//! auto-fix orchestrator\n",
    );
}

#[test]
fn conforming_workspace_reports_no_aes706_findings() {
    let tmp = tempfile::tempdir().expect("temp dir must be creatable");
    let root = tmp.path();
    write_conforming_workspace(root);

    let findings = audit(root);
    let codes: BTreeSet<&str> = findings.iter().map(|(code, _, _)| code.as_str()).collect();

    assert!(
        !codes.contains("AES706"),
        "a conforming workspace must report zero AES706 findings; got {codes:?}"
    );
}

#[test]
fn pr_la_id_without_folder_fires_aes706() {
    let tmp = tempfile::tempdir().expect("temp dir must be creatable");
    let root = tmp.path();
    write_faulty_workspace(root);

    let findings = audit(root);
    let codes: BTreeSet<&str> = findings.iter().map(|(code, _, _)| code.as_str()).collect();

    assert!(
        codes.contains("AES706"),
        "PR-LA-001 with no crates/filesystem must fire AES706; got {codes:?}"
    );
}

#[test]
fn fr_id_wrong_prefix_fires_aes706() {
    let tmp = tempfile::tempdir().expect("temp dir must be creatable");
    let root = tmp.path();
    write_faulty_workspace(root);

    let findings = audit(root);
    let types: BTreeSet<&str> = findings.iter().map(|(_, v, _)| v.as_str()).collect();

    assert!(
        types.contains("pr_fr_id_mismatch"),
        "FR-005B in crates/filesystem must fire pr_fr_id_mismatch; got {types:?}"
    );
}

#[test]
fn missing_frd_fires_aes706() {
    let tmp = tempfile::tempdir().expect("temp dir must be creatable");
    let root = tmp.path();
    write_faulty_workspace(root);

    let findings = audit(root);
    let types: BTreeSet<&str> = findings.iter().map(|(_, v, _)| v.as_str()).collect();

    assert!(
        types.contains("pr_missing_frd"),
        "a crate folder with no FRD.md must fire pr_missing_frd; got {types:?}"
    );
}

#[test]
fn pr_la_id_naming_existing_folder_reports_clean() {
    let tmp = tempfile::tempdir().expect("temp dir must be creatable");
    let root = tmp.path();
    write_conforming_workspace(root);

    let findings = audit(root);
    let codes: BTreeSet<&str> = findings.iter().map(|(code, _, _)| code.as_str()).collect();

    assert!(
        !codes.contains("AES706"),
        "PR-LA-001 naming existing crates/filesystem must be clean; got {codes:?}"
    );
}

/// Inserting a new crate folder into an already-conforming workspace must not
/// cascade-rename existing PR ids. Only the new folder's id is missing.
#[test]
fn inserting_folder_does_not_renumber_existing_ids() {
    let tmp = tempfile::tempdir().expect("temp dir must be creatable");
    let root = tmp.path();
    // Two conforming folders: cli + filesystem, each named by one PR id.
    for (folder, pr_num, fr_prefix) in [
        ("cli", "001", "Cli"),
        ("filesystem", "002", "Filesystem"),
    ] {
        write(
            &root.join(format!("crates/{folder}/src/agent_{folder}_orchestrator.rs")),
            &format!("//! {folder} orchestrator\n"),
        );
        write(
            &root.join(format!("crates/{folder}/FRD.md")),
            &format!("# FRD — {folder}\n\n### FR-{fr_prefix}-001\n"),
        );
    }
    write(
        &root.join("PRD.md"),
        "# PRD\n\n### PR-LA-001: CLI commands\n\n### PR-LA-002: Filesystem scanning\n",
    );
    write(
        &root.join("ROADMAP.md"),
        "# ROADMAP\n\n### PR-LA-001: CLI commands\n\n### PR-LA-002: Filesystem scanning\n",
    );

    // Baseline: zero AES706 findings.
    let baseline = audit(root);
    assert!(
        !baseline
            .iter()
            .any(|(code, _, _)| code == "AES706"),
        "two conforming folders with two matching PR ids must be clean; got {baseline:?}"
    );

    // Insert a new crate folder `logger` alphabetically between `cli` and
    // `filesystem` — but only add one new PR id for it. Existing ids keep
    // their numbers; no cascade is expected.
    write(
        &root.join("crates/logger/src/agent_logger_orchestrator.rs"),
        "//! logger orchestrator\n",
    );
    write(
        &root.join("crates/logger/FRD.md"),
        "# FRD — logger\n\n### FR-Logger-001\n",
    );
    write(
        &root.join("PRD.md"),
        "# PRD\n\n\
         ### PR-LA-001: CLI commands\n\n\
         ### PR-LA-002: Filesystem scanning\n\n\
         ### PR-LA-003: Logger pipeline\n",
    );
    write(
        &root.join("ROADMAP.md"),
        "# ROADMAP\n\n\
         ### PR-LA-001: CLI commands\n\n\
         ### PR-LA-002: Filesystem scanning\n\n\
         ### PR-LA-003: Logger pipeline\n",
    );

    let after_insert = audit(root);
    let aes706: Vec<_> = after_insert
        .iter()
        .filter(|(code, _, _)| code == "AES706")
        .collect();
    assert!(
        aes706.is_empty(),
        "inserting a third folder with a new PR id must not fire AES706; got {aes706:?}"
    );
}

/// Folders are all correct, but the spec titles are not: `crates/filesystem`
/// exists while both PRD.md and ROADMAP.md title PR-LA-001 with
/// "Multi-language scanning", which names no folder.
fn write_wrong_title_workspace(root: &Path) {
    fs::create_dir_all(root.join("crates/filesystem")).unwrap();
    write(
        &root.join("crates/filesystem/FRD.md"),
        "# FRD — filesystem\n\n## Functional Requirements\n\n### FR-Filesystem-001\n",
    );
    write(
        &root.join("PRD.md"),
        "# PRD\n\n### PR-LA-001: Multi-language scanning (Rust, Python, JS/TS)\n",
    );
    write(
        &root.join("ROADMAP.md"),
        "# ROADMAP\n\n### PR-LA-001: Multi-language scanning (Rust, Python, JS/TS)\n",
    );
}

#[test]
fn pr_la_title_not_naming_folder_fires_in_prd_and_roadmap() {
    let tmp = tempfile::tempdir().expect("temp dir must be creatable");
    let root = tmp.path();
    write_wrong_title_workspace(root);

    let findings = audit(root);
    let mismatch_targets: Vec<&str> = findings
        .iter()
        .filter(|(code, violation, _)| code == "AES706" && violation == "pr_id_mismatch")
        .map(|(_, _, file)| file.as_str())
        .collect();

    assert!(
        mismatch_targets.contains(&"PRD.md"),
        "PRD.md titled 'Multi-language scanning' while crates/filesystem exists must fire pr_id_mismatch; got {mismatch_targets:?}"
    );
    assert!(
        mismatch_targets.contains(&"ROADMAP.md"),
        "ROADMAP.md titled 'Multi-language scanning' while crates/filesystem exists must fire pr_id_mismatch; got {mismatch_targets:?}"
    );
}

#[test]
fn title_naming_its_folder_reports_no_mismatch() {
    let tmp = tempfile::tempdir().expect("temp dir must be creatable");
    let root = tmp.path();
    write_conforming_workspace(root);

    let findings = audit(root);
    let mismatches: Vec<(String, String)> = findings
        .iter()
        .filter(|(code, violation, _)| code == "AES706" && violation == "pr_id_mismatch")
        .map(|(_, violation, file)| (violation.clone(), file.clone()))
        .collect();

    assert!(
        mismatches.is_empty(),
        "'### PR-LA-001: Filesystem scanning' names crates/filesystem, so no mismatch may fire; got {mismatches:?}"
    );
}

// ─── Sub-issue 1: the violation name carries no hardcoded segment ──────────

/// The project in psd-timelapse names its ids `PR-PSD-001`, not `PR-LA-001`,
/// and rejects a PHASE folder titled with a bytecode cache name. Whatever the
/// segment, the violation the linter reports must be `pr_id_mismatch` — a name
/// that does not bake lint-arwaky's own `LA` into another project's output.
#[test]
fn violation_names_carry_no_hardcoded_project_segment() {
    let tmp = tempfile::tempdir().expect("temp dir must be creatable");
    let root = tmp.path();
    write(
        &root.join("crates/viewer/FRD.md"),
        "# FRD — viewer\n\n### FR-Viewer-001\n",
    );
    write(
        &root.join("crates/viewer/src/agent_viewer_orchestrator.rs"),
        "//! viewer orchestrator\n",
    );
    write(
        &root.join("PRD.md"),
        "# PRD\n\n### PR-PSD-001: renderer\n\n### PR-PSD-002: orphan\n",
    );
    write(
        &root.join("ROADMAP.md"),
        "# ROADMAP\n\n### PR-PSD-001: renderer\n",
    );

    let aes706 = mapping_findings(&audit(root));

    assert!(
        aes706
            .iter()
            .any(|(_, violation, _)| violation == "pr_id_mismatch"),
        "a PR-PSD id with no folder at its position must fire 'pr_id_mismatch'; got {aes706:#?}"
    );
    assert!(
        aes706
            .iter()
            .all(|(_, violation, _)| !violation.contains("_la_")),
        "no AES706 violation name may hardcode the `la` segment; got {aes706:#?}"
    );
}

// ─── Sub-issue 2: phantom folders never appear in the folder set ─────────

/// A Python member dir holds `__pycache__` beside its real modules once the
/// project has been imported. The cache must not appear in the folder set,
/// so no id can name it and no folder check reports it.
#[test]
fn cache_directory_is_not_in_the_folder_set() {
    let tmp = tempfile::tempdir().expect("temp dir must be creatable");
    let root = tmp.path();
    write(
        &root.join("modules/animator/agent_animator_orchestrator.py"),
        "# animator orchestrator\n",
    );
    write(
        &root.join("modules/animator/FRD.md"),
        "# FRD — animator\n\n### FR-Animator-001\n",
    );
    write(
        &root.join("modules/api/agent_api_orchestrator.py"),
        "# api orchestrator\n",
    );
    write(
        &root.join("modules/api/FRD.md"),
        "# FRD — api\n\n### FR-Api-001\n",
    );
    fs::create_dir_all(root.join("modules/__pycache__")).expect("cache dir must be creatable");
    fs::write(
        root.join("modules/__pycache__/animator.cpython-312.pyc"),
        "bytecode",
    )
    .expect("cache file must be writable");
    write(
        &root.join("PRD.md"),
        "# PRD\n\n### PR-PSD-001: Animator pipeline\n\n### PR-PSD-002: Api surface\n",
    );
    write(
        &root.join("ROADMAP.md"),
        "# ROADMAP\n\n### PR-PSD-001: Animator pipeline\n\n### PR-PSD-002: Api surface\n",
    );

    let aes706 = mapping_findings(&audit(root));

    assert!(
        aes706.is_empty(),
        "modules/__pycache__ must not appear in the folder set; got {aes706:#?}"
    );
}

/// A build/dependency directory: `node_modules` in a TypeScript member dir
/// is not a package, and must not be reported as a folder without a
/// `PR-<segment>` id either.
#[test]
fn dependency_directory_is_not_reported_as_a_crate_folder() {
    let tmp = tempfile::tempdir().expect("temp dir must be creatable");
    let root = tmp.path();
    write(
        &root.join("packages/auth/surface_auth_command.ts"),
        "// auth command\n",
    );
    write(&root.join("packages/auth/DESIGN.md"), "# DESIGN — auth\n");
    write(
        &root.join("packages/client/surface_client_command.ts"),
        "// client command\n",
    );
    write(
        &root.join("packages/client/DESIGN.md"),
        "# DESIGN — client\n",
    );
    fs::create_dir_all(root.join("packages/node_modules/left-pad"))
        .expect("dependency dir must be creatable");
    write(
        &root.join("PRD.md"),
        "# PRD\n\n### PR-TS-001: Auth surface\n\n### PR-TS-002: Client surface\n",
    );
    write(
        &root.join("ROADMAP.md"),
        "# ROADMAP\n\n### PR-TS-001: Auth surface\n\n### PR-TS-002: Client surface\n",
    );

    let findings = audit(root);
    let reporter: Vec<&(String, String, String)> = findings
        .iter()
        .filter(|(_, _, file)| file.contains("node_modules"))
        .collect();

    assert!(
        reporter.is_empty(),
        "packages/node_modules must never be reported as a crate folder; got {reporter:#?}"
    );
}

// ─── Sub-issue 3: one folder set per language ──────────────────────────────

/// A multi-language project documents one `PR-<segment>` sequence per language.
/// Each sequence must be audited against its own member dir's folder names,
/// not against one flattened list of every language's folders.
#[test]
fn multi_language_document_scopes_each_sequence_to_its_own_member() {
    let tmp = tempfile::tempdir().expect("temp dir must be creatable");
    let root = tmp.path();
    // Python modules, sorted: animator, api, cli.
    for folder in ["animator", "api", "cli"] {
        write(
            &root.join(format!("modules/{folder}/agent_{folder}_orchestrator.py")),
            "# orchestrator\n",
        );
    }
    // TypeScript packages, sorted: auth, client, config.
    for folder in ["auth", "client", "config"] {
        write(
            &root.join(format!("packages/{folder}/surface_{folder}_command.ts")),
            "// command\n",
        );
        write(
            &root.join(format!("packages/{folder}/DESIGN.md")),
            "# DESIGN\n",
        );
    }
    write(
        &root.join("PRD.md"),
        "# PRD\n\n\
         ### PR-PY-001: Animator pipeline\n\n\
         ### PR-PY-002: Api surface\n\n\
         ### PR-PY-003: Cli surface\n\n\
         ### PR-TS-001: Auth surface\n\n\
         ### PR-TS-002: Client surface\n\n\
         ### PR-TS-003: Config surface\n",
    );
    write(
        &root.join("ROADMAP.md"),
        "# ROADMAP\n\n\
         ### PR-PY-001: Animator pipeline\n\n\
         ### PR-PY-002: Api surface\n\n\
         ### PR-PY-003: Cli surface\n\n\
         ### PR-TS-001: Auth surface\n\n\
         ### PR-TS-002: Client surface\n\n\
         ### PR-TS-003: Config surface\n",
    );

    let mismatches = mapping_findings(&audit(root));

    assert!(
        mismatches.is_empty(),
        "each language's PR sequence must match its own member's folder names; got {mismatches:#?}"
    );
}

// ─── Sub-issue 4: lane binding is content-driven ───────────────────────────

/// `member_lanes` used to bind spec segments to member dirs positionally via
/// `members.iter().zip(segments)` whenever the counts matched. That assumed
/// segment order equals member dir order (`crates`, `modules`, `packages`), so
/// a document listing `PR-PY-…` then `PR-RS-…` while members are ordered
/// `crates`, `modules` would bind `crates`→`PY` and `modules`→`RS`, emitting
/// false `pr_id_mismatch`/`pr_folder_without_pr_id` findings. The binding now
/// derives from which member's folders the segment's titles actually name, so
/// segment order never has to match member dir order.
#[test]
fn segment_order_does_not_match_member_order_does_not_misbind() {
    let tmp = tempfile::tempdir().expect("temp dir must be creatable");
    let root = tmp.path();

    // crates/viewer (Rust), modules/animator + modules/api (Python).
    write(
        &root.join("crates/viewer/src/agent_viewer_orchestrator.rs"),
        "//! viewer orchestrator\n",
    );
    write(
        &root.join("crates/viewer/FRD.md"),
        "# FRD — viewer\n\n### FR-Viewer-001\n",
    );
    write(
        &root.join("modules/animator/agent_animator_orchestrator.py"),
        "# animator orchestrator\n",
    );
    write(
        &root.join("modules/animator/FRD.md"),
        "# FRD — animator\n\n### FR-Animator-001\n",
    );
    write(
        &root.join("modules/api/agent_api_orchestrator.py"),
        "# api orchestrator\n",
    );
    write(
        &root.join("modules/api/FRD.md"),
        "# FRD — api\n\n### FR-Api-001\n",
    );

    // Segments declared PY then RS, while members are ordered crates then modules.
    // Positional zip would bind crates→PY and modules→RS — wrong. Content binding
    // binds PY→modules (animator/api) and RS→crates (viewer).
    write(
        &root.join("PRD.md"),
        "# PRD\n\n\
         ### PR-PY-001: Animator pipeline\n\n\
         ### PR-PY-002: Api surface\n\n\
         ### PR-RS-001: Viewer surface\n",
    );
    write(
        &root.join("ROADMAP.md"),
        "# ROADMAP\n\n\
         ### PR-PY-001: Animator pipeline\n\n\
         ### PR-PY-002: Api surface\n\n\
         ### PR-RS-001: Viewer surface\n",
    );

    let mismatches = mapping_findings(&audit(root));

    assert!(
        mismatches.is_empty(),
        "segment order must not have to match member dir order; got {mismatches:#?}"
    );
}

/// When the number of declared `PR-<segment>` sequences differs from the
/// number of member dirs, each segment must still bind to the member whose
/// folders its titles name, and a member with no segment must not be folded
/// into another segment's merged folder set.
#[test]
fn segment_count_mismatch_binds_each_segment_to_its_own_member() {
    let tmp = tempfile::tempdir().expect("temp dir must be creatable");
    let root = tmp.path();

    // crates/viewer (Rust), modules/animator (Python), packages/auth (TS).
    // Only RS and PY segments are declared — packages/auth gets none.
    write(
        &root.join("crates/viewer/src/agent_viewer_orchestrator.rs"),
        "//! viewer orchestrator\n",
    );
    write(
        &root.join("crates/viewer/FRD.md"),
        "# FRD — viewer\n\n### FR-Viewer-001\n",
    );
    write(
        &root.join("modules/animator/agent_animator_orchestrator.py"),
        "# animator orchestrator\n",
    );
    write(
        &root.join("modules/animator/FRD.md"),
        "# FRD — animator\n\n### FR-Animator-001\n",
    );
    write(
        &root.join("packages/auth/surface_auth_command.ts"),
        "// auth command\n",
    );
    write(&root.join("packages/auth/DESIGN.md"), "# DESIGN — auth\n");

    // 2 segments (RS, PY) vs 3 members (crates, modules, packages): count
    // mismatch. RS→crates/viewer, PY→modules/animator; packages/auth has no
    // segment so its folder is named by no id.
    write(
        &root.join("PRD.md"),
        "# PRD\n\n\
         ### PR-RS-001: Viewer surface\n\n\
         ### PR-PY-001: Animator pipeline\n",
    );
    write(
        &root.join("ROADMAP.md"),
        "# ROADMAP\n\n\
         ### PR-RS-001: Viewer surface\n\n\
         ### PR-PY-001: Animator pipeline\n",
    );

    let findings = audit(root);
    let folder_without_pr_id: Vec<&str> = findings
        .iter()
        .filter(|(code, violation, _)| code == "AES706" && violation == "pr_folder_without_pr_id")
        .map(|(_, _, file)| file.as_str())
        .collect();

    // packages/auth holds no PR-<segment> id naming it, so it is reported once.
    assert!(
        folder_without_pr_id.contains(&"packages/auth"),
        "a member with no segment must report its folder named by no id; got {folder_without_pr_id:#?}"
    );
    assert_eq!(
        folder_without_pr_id.len(),
        1,
        "only packages/auth is named by no id; crates/viewer and modules/animator are named; got {folder_without_pr_id:#?}"
    );

    // No pr_id_mismatch: RS and PY bind to the right members.
    let mismatches: Vec<&str> = findings
        .iter()
        .filter(|(code, violation, _)| code == "AES706" && violation == "pr_id_mismatch")
        .map(|(_, _, file)| file.as_str())
        .collect();
    assert!(
        mismatches.is_empty(),
        "segments bound by title must not emit pr_id_mismatch; got {mismatches:#?}"
    );
}

// ─── Sub-issue 5: shared folders are exempt from PR id requirement ─────────

/// A `shared` (or `kernel`) crate folder is a shared contract layer exempt
/// from the PR id / FRD requirement, so it must not appear in the
/// PR-<segment> folder set. When a member dir holds `packages/shared` alongside
/// feature packages, the sequence names only the feature folders.
#[test]
fn shared_folder_is_exempt_from_pr_id_requirement() {
    let tmp = tempfile::tempdir().expect("temp dir must be creatable");
    let root = tmp.path();
    // packages/shared: shared layer, no FRD.md, must not need a PR id.
    fs::create_dir_all(root.join("packages/shared/src")).unwrap();
    write(
        &root.join("packages/shared/src/styles.css"),
        "/* shared styles */\n",
    );
    // packages/viewer: a real feature surface with FRD.md.
    write(
        &root.join("packages/viewer/surface_viewer_command.ts"),
        "// viewer command\n",
    );
    write(
        &root.join("packages/viewer/DESIGN.md"),
        "# DESIGN — viewer\n",
    );
    // PRD maps PR-PSD-001 to viewer only; shared needs no id.
    write(
        &root.join("PRD.md"),
        "# PRD\n\n### PR-PSD-001: Viewer surface\n",
    );
    write(
        &root.join("ROADMAP.md"),
        "# ROADMAP\n\n### PR-PSD-001: Viewer surface\n",
    );

    let aes706 = mapping_findings(&audit(root));

    assert!(
        aes706.is_empty(),
        "packages/shared must not appear in the PR folder set; got {aes706:#?}"
    );
}

/// The same exemption applies to a Rust member dir: `crates/shared` must not
/// be reported as a crate folder without a PR id.
#[test]
fn shared_folder_in_rust_member_is_exempt() {
    let tmp = tempfile::tempdir().expect("temp dir must be creatable");
    let root = tmp.path();
    // crates/shared: shared kernel crate.
    fs::create_dir_all(root.join("crates/shared/src")).unwrap();
    write(
        &root.join("crates/shared/src/lib.rs"),
        "//! shared contracts\n",
    );
    // crates/cli: a feature crate.
    write(
        &root.join("crates/cli/src/agent_cli_orchestrator.rs"),
        "//! cli orchestrator\n",
    );
    write(
        &root.join("crates/cli/FRD.md"),
        "# FRD — cli\n\n### FR-Cli-001\n",
    );
    write(
        &root.join("PRD.md"),
        "# PRD\n\n### PR-LA-001: Cli surface\n",
    );
    write(
        &root.join("ROADMAP.md"),
        "# ROADMAP\n\n### PR-LA-001: Cli surface\n",
    );

    let aes706 = mapping_findings(&audit(root));

    assert!(
        aes706.is_empty(),
        "crates/shared must not appear in the PR folder set; got {aes706:#?}"
    );
}

/// The same exemption applies to a Python member dir: `modules/shared` must
/// not be reported as a module without a PR id.
#[test]
fn shared_folder_in_python_member_is_exempt() {
    let tmp = tempfile::tempdir().expect("temp dir must be creatable");
    let root = tmp.path();
    // modules/shared: shared contract layer, no FRD.md.
    write(
        &root.join("modules/shared/contract_shared_protocol.py"),
        "# shared protocol\n",
    );
    // modules/animator: a feature module.
    write(
        &root.join("modules/animator/agent_animator_orchestrator.py"),
        "# animator orchestrator\n",
    );
    write(
        &root.join("modules/animator/FRD.md"),
        "# FRD — animator\n\n### FR-Animator-001\n",
    );
    write(
        &root.join("PRD.md"),
        "# PRD\n\n### PR-PSD-001: Animator pipeline\n",
    );
    write(
        &root.join("ROADMAP.md"),
        "# ROADMAP\n\n### PR-PSD-001: Animator pipeline\n",
    );

    let aes706 = mapping_findings(&audit(root));

    assert!(
        aes706.is_empty(),
        "modules/shared must not appear in the PR folder set; got {aes706:#?}"
    );
}
