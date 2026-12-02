// PURPOSE: StructureOrchestrator — routes audit requests to the three
// structural-auditor capability seams (AES701, AES702, AES703) and folds
// their findings into the aggregate response.
use crate::contract_structure_aggregate::IStructureAggregate;
use crate::contract_structure_protocol::{
    IStructureFeatureHealthProtocol, IStructureMemberRootProtocol, IStructurePrLaProtocol,
    IStructureSharedPurityProtocol, IStructureSurfacePurityProtocol, IStructureTestSuiteProtocol,
};
use crate::taxonomy_structure_rules_request::{StructureFinding, StructureRequest};
use crate::taxonomy_structure_rules_response::StructureResponse;
use crate::utility_structure_parsers::sorted;
use std::sync::Arc;

/// Orchestrates the folder-layout audit over six capability seams.
pub struct StructureOrchestrator {
    shared: Arc<dyn IStructureSharedPurityProtocol>,
    feature: Arc<dyn IStructureFeatureHealthProtocol>,
    surface: Arc<dyn IStructureSurfacePurityProtocol>,
    test_suite: Arc<dyn IStructureTestSuiteProtocol>,
    member_root: Arc<dyn IStructureMemberRootProtocol>,
    pr_la: Arc<dyn IStructurePrLaProtocol>,
}

impl IStructureAggregate for StructureOrchestrator {
    fn execute(&self, request: StructureRequest) -> StructureResponse {
        let s1 = self.shared.audit_shared(request.clone());
        let s2 = self.feature.audit_feature(request.clone());
        let s3 = self.surface.audit_surface(request.clone());
        let s4 = self.test_suite.audit_test_suite(request.clone());
        let s5 = self.member_root.audit_member_root(request.clone());
        let s6 = self.pr_la.audit_pr_la_folder(request);
        let mut all: Vec<StructureFinding> = Vec::new();
        for response in [s1, s2, s3, s4, s5, s6] {
            let StructureResponse::Findings { findings } = response;
            all.extend(findings);
        }
        StructureResponse::Findings {
            findings: sorted(all),
        }
    }
}

impl StructureOrchestrator {
    /// Wrap six capability seams in a fresh orchestrator.
    pub fn new(
        shared: Arc<dyn IStructureSharedPurityProtocol>,
        feature: Arc<dyn IStructureFeatureHealthProtocol>,
        surface: Arc<dyn IStructureSurfacePurityProtocol>,
        test_suite: Arc<dyn IStructureTestSuiteProtocol>,
        member_root: Arc<dyn IStructureMemberRootProtocol>,
        pr_la: Arc<dyn IStructurePrLaProtocol>,
    ) -> Self {
        Self {
            shared,
            feature,
            surface,
            test_suite,
            member_root,
            pr_la,
        }
    }
}
