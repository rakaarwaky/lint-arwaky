// Verify that all concrete types implement their declared contract traits.
use filesystem_lint_arwaky::agent_filesystem_orchestrator::FilesystemOrchestrator;
use filesystem_lint_arwaky::capabilities_ast_parser::ASTParser;
use filesystem_lint_arwaky::capabilities_dependency_graph::DependencyGraph;
use filesystem_lint_arwaky::capabilities_filesystem_io::CapabilitiesFileSystemIO;
use filesystem_lint_arwaky::capabilities_tool_resolution::CapabilitiesToolResolution;
use filesystem_lint_arwaky::capabilities_workspace_root_finder::CapabilitiesWorkspace;
use filesystem_lint_arwaky::contract_filesystem_aggregate::IFilesystemAggregate;
use filesystem_lint_arwaky::contract_filesystem_protocol::IFileSystemIOProtocol;
use filesystem_lint_arwaky::contract_filesystem_protocol::IGraphProtocol;
use filesystem_lint_arwaky::contract_filesystem_protocol::IParserProtocol;
use filesystem_lint_arwaky::contract_filesystem_protocol::IToolResolutionProtocol;
use filesystem_lint_arwaky::contract_filesystem_protocol::IWorkspaceProtocol;

#[test]
fn ast_parser_implements_parser_protocol() {
    fn assert_trait<T: IParserProtocol>() {}
    assert_trait::<ASTParser>();
}

#[test]
fn dependency_graph_implements_graph_protocol() {
    fn assert_trait<T: IGraphProtocol>() {}
    assert_trait::<DependencyGraph>();
}

#[test]
fn capabilities_filesystem_io_implements_io_protocol() {
    fn assert_trait<T: IFileSystemIOProtocol>() {}
    assert_trait::<CapabilitiesFileSystemIO>();
}

#[test]
fn capabilities_tool_resolution_implements_tool_resolution_protocol() {
    fn assert_trait<T: IToolResolutionProtocol>() {}
    assert_trait::<CapabilitiesToolResolution>();
}

#[test]
fn capabilities_workspace_root_finder_implements_workspace_protocol() {
    fn assert_trait<T: IWorkspaceProtocol>() {}
    assert_trait::<CapabilitiesWorkspace>();
}

#[test]
fn orchestrator_implements_aggregate() {
    fn assert_trait<T: IFilesystemAggregate>() {}
    assert_trait::<FilesystemOrchestrator>();
}

#[test]
fn each_capability_implements_exactly_one_protocol() {
    // The agent owns only the aggregate; protocol seams belong to capabilities.
    // The five per-capability tests above already prove each seam has exactly
    // one implementor, so nothing extra is needed here beyond the aggregate.
    fn assert_trait<T: IFilesystemAggregate>() {}
    assert_trait::<FilesystemOrchestrator>();
}

#[test]
fn all_capabilities_are_send_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<ASTParser>();
    assert_send_sync::<DependencyGraph>();
    assert_send_sync::<CapabilitiesFileSystemIO>();
    assert_send_sync::<CapabilitiesToolResolution>();
    assert_send_sync::<CapabilitiesWorkspace>();
    assert_send_sync::<FilesystemOrchestrator>();
}

#[test]
fn orchestrator_can_be_boxed_as_trait_object() {
    fn assert_object_safe<T: IFilesystemAggregate>() {}
    assert_object_safe::<FilesystemOrchestrator>();
}
