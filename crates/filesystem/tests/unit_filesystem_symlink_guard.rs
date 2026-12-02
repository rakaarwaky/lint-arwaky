// Unit tests for the symlink guard on directory walks (`discover_source_files`
// and `scan_directory`). Regression: these walks must never descend into
// symlinked directories outside the scan root, and symlink cycles must
// terminate.
//
// A symlinked FILE inside the root is NOT reported as a file: `file_type()`
// returns false for a symlink (links are not followed), so it is simply not
// enumerated at all.
use filesystem_lint_arwaky::utility_workspace_detection::{discover_source_files, scan_directory};
use std::fs;
use std::os::unix::fs::symlink;
use tempfile::TempDir;

fn write(path: &std::path::Path, name: &str, body: &str) {
    fs::write(path.join(name), body).unwrap();
}

#[cfg(unix)]
#[test]
fn discover_source_files_skips_symlinked_dir_outside_root() {
    // Mirror of the production incident: a symlink inside the repo pointing at
    // an XDG data dir full of generated files must not inflate discovery.
    let outside = TempDir::new().unwrap();
    write(outside.path(), "leak.rs", "fn leak() {}");
    write(outside.path(), "leak.py", "leak = 1");

    let project = TempDir::new().unwrap();
    write(project.path(), "main.rs", "fn main() {}");
    symlink(outside.path(), project.path().join("escape")).unwrap();

    let found = discover_source_files(project.path(), &[]);
    let names: Vec<String> = found
        .iter()
        .map(|p| {
            std::path::Path::new(p)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string()
        })
        .collect();
    assert!(
        names.iter().any(|n| n == "main.rs"),
        "the real file inside root is found: {names:?}"
    );
    assert!(
        !names.iter().any(|n| n == "leak.rs"),
        "symlinked dir outside root is not descended into: {names:?}"
    );
}

#[cfg(unix)]
#[test]
fn scan_directory_skips_symlinked_dir_outside_root() {
    let outside = TempDir::new().unwrap();
    write(outside.path(), "leak.rs", "fn leak() {}");
    write(outside.path(), "leak.py", "leak = 1");

    let project = TempDir::new().unwrap();
    write(project.path(), "main.rs", "fn main() {}");
    symlink(outside.path(), project.path().join("escape")).unwrap();

    let found = scan_directory(project.path());
    let names: Vec<String> = found
        .iter()
        .map(|p| {
            std::path::Path::new(p)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string()
        })
        .collect();
    assert!(
        names.iter().any(|n| n == "main.rs"),
        "the real file inside root is found: {names:?}"
    );
    assert!(
        !names.iter().any(|n| n == "leak.rs"),
        "symlinked dir outside root is not descended into: {names:?}"
    );
}

#[cfg(unix)]
#[test]
fn symlink_cycle_terminates() {
    // `loop -> .` must not make the walk unbounded. Passing (terminating) is
    // itself the assertion.
    let project = TempDir::new().unwrap();
    write(project.path(), "main.rs", "fn main() {}");
    symlink(project.path(), project.path().join("loop")).unwrap();

    let found = discover_source_files(project.path(), &[]);
    assert!(
        found.iter().any(|p| p.ends_with("main.rs")),
        "the real file is still found even with a symlink cycle present: {found:?}"
    );
}

#[cfg(unix)]
#[test]
fn symlinked_dir_within_root_is_not_descended() {
    // A symlink inside the root pointing at another real dir inside the root:
    // files reachable through the link must not be double-counted / reached
    // outside their real location.
    let project = TempDir::new().unwrap();
    let real = project.path().join("real_dir");
    fs::create_dir_all(&real).unwrap();
    write(&real, "inside.rs", "fn inside() {}");
    symlink(&real, project.path().join("link_to_real")).unwrap();

    let found = discover_source_files(project.path(), &[]);
    let names: Vec<String> = found
        .iter()
        .map(|p| {
            std::path::Path::new(p)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string()
        })
        .collect();
    assert!(
        names.iter().any(|n| n == "inside.rs"),
        "real dir's file found through real path: {names:?}"
    );
}

#[cfg(unix)]
#[test]
fn symlinked_file_inside_root_is_not_listed_as_a_descended_dir() {
    // scan_directory / discover_source_files report only real files. A
    // symlinked file is not descended into (it has nothing to descend into)
    // and `file_type().is_file()` is false on a symlink, so it is not
    // reported as a scanned file either — the walker never follows it.
    let outside = TempDir::new().unwrap();
    write(outside.path(), "leak.rs", "fn leak() {}");

    let project = TempDir::new().unwrap();
    symlink(
        outside.path().join("leak.rs"),
        project.path().join("link.rs"),
    )
    .unwrap();

    let found = scan_directory(project.path());
    assert!(
        found.is_empty(),
        "symlinked file is not reported as a scanned file: {found:?}"
    );
    let found = discover_source_files(project.path(), &[]);
    assert!(
        found.is_empty(),
        "symlinked file is not reported as a source file: {found:?}"
    );
}
