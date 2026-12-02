// Smoke tests — verify maintenance container and core operations complete within 5s.
use maintenance_lint_arwaky::IMaintenanceAggregate;
use maintenance_lint_arwaky::root_maintenance_container::MaintenanceContainer;

#[test]
fn maintenance_container_creates() {
    let start = std::time::Instant::now();
    let fc = filesystem::root_filesystem_container::FilesystemContainer::new();
    let filesystem = fc.orchestrator();
    let container_io = fc.io();
    let _container = MaintenanceContainer::new(filesystem, container_io);
    let elapsed = start.elapsed();
    assert!(
        elapsed.as_secs() < 5,
        "Smoke test exceeded 5s: {:?}",
        elapsed
    );
}

#[test]
fn maintenance_orchestrator_creates() {
    let start = std::time::Instant::now();
    let fc = filesystem::root_filesystem_container::FilesystemContainer::new();
    let filesystem = fc.orchestrator();
    let container_io = fc.io();
    let container = MaintenanceContainer::new(filesystem, container_io);
    let _orch = container.orchestrator();
    let elapsed = start.elapsed();
    assert!(
        elapsed.as_secs() < 5,
        "Smoke test exceeded 5s: {:?}",
        elapsed
    );
}

#[test]
fn maintenance_orchestrator_is_trait_object() {
    let start = std::time::Instant::now();
    let fc = filesystem::root_filesystem_container::FilesystemContainer::new();
    let filesystem = fc.orchestrator();
    let container_io = fc.io();
    let container = MaintenanceContainer::new(filesystem, container_io);
    let orch = container.orchestrator();
    let _: std::sync::Arc<dyn IMaintenanceAggregate> = orch;
    let elapsed = start.elapsed();
    assert!(
        elapsed.as_secs() < 5,
        "Smoke test exceeded 5s: {:?}",
        elapsed
    );
}
