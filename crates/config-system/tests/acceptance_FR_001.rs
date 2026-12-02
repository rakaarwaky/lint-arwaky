// FR-001 — Project Config Discovery
mod mock_common;

use config_system_lint_arwaky::ConfigRequest;
use shared::FilePath;
use std::fs;
use tempfile::TempDir;

#[test]
fn us1_config_in_project_root_is_found() {
    let tmp = TempDir::new().unwrap();
    fs::write(
        tmp.path().join("lint_arwaky.config.yaml"),
        "architecture:\n  enabled: true\n  rules: []\n",
    )
    .unwrap();
    fs::write(tmp.path().join("Cargo.toml"), "[package]\nname=\"x\"\n").unwrap();
    let fp = FilePath::new(tmp.path().to_string_lossy().to_string()).unwrap();
    let result = mock_common::make_container()
        .orchestrator()
        .execute(ConfigRequest::load_project_config(&fp))
        .into_config_result();
    assert!(result.source.path.value.contains("lint_arwaky.config.yaml"));
    assert!(
        !result
            .warnings
            .iter()
            .any(|w| w.contains("No config file found"))
    );
}

#[test]
fn us1_config_in_parent_directory_is_found() {
    let tmp = TempDir::new().unwrap();
    fs::write(
        tmp.path().join("lint_arwaky.config.yaml"),
        "architecture:\n  enabled: true\n  rules: []\n",
    )
    .unwrap();
    let nested = tmp.path().join("src").join("deep");
    fs::create_dir_all(&nested).unwrap();
    let fp = FilePath::new(nested.to_string_lossy().to_string()).unwrap();
    let result = mock_common::make_container()
        .orchestrator()
        .execute(ConfigRequest::load_for_language(&fp, ConfigLanguage::Rust))
        .into_config_result();
    assert!(result.source.path.value.contains("lint_arwaky.config.yaml"));
}

use config_system_lint_arwaky::ConfigLanguage;
