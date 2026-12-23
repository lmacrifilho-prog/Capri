//! Fixtures de integração para testes de camadas consumidoras da Application.
//!
//! Este módulo é compilado somente quando a feature `test-support` é habilitada.
//! Ele centraliza detalhes Domain/dispatcher para que testes de apresentação
//! não precisem importar diretamente tipos internos de outras camadas.

use crate::tools::{
    ToolAuditEvent, ToolAuditFailure, ToolAuditSink, ToolApprovalLedger, ToolCancellation,
    ToolDispatcher, ToolExecutionFailure, ToolExecutor, ToolPolicyEngine, ToolRegistry,
};
use crate::ApplicationRuntime;
use capri_domain::skills::SkillPackage;
use capri_domain::tools::{
    ToolId, ToolManifest, ToolOrigin, ToolPermission, ToolRisk, ToolSchema, ToolValue,
    ToolVersion,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

struct ReviewFixtureExecutor;

impl ToolExecutor for ReviewFixtureExecutor {
    fn execute(
        &self,
        _manifest: &ToolManifest,
        _invocation: &crate::tools::ToolInvocation,
        _cancellation: &ToolCancellation,
    ) -> Result<ToolValue, ToolExecutionFailure> {
        Ok(ToolValue::Boolean(true))
    }
}

struct ReviewFixtureAudit;

impl ToolAuditSink for ReviewFixtureAudit {
    fn record(&self, _event: ToolAuditEvent) -> Result<(), ToolAuditFailure> {
        Ok(())
    }
}

/// Builds an Application runtime containing one benign, inactive, reviewable
/// Skill. The central policy has no grants; the fixture is for UI review tests.
pub fn runtime_with_reviewable_skill() -> ApplicationRuntime {
    let manifest = ToolManifest::new(
        ToolId::new("text-metrics").expect("fixture tool ID is valid"),
        ToolVersion::new(1, 0, 0),
        "Read-only Skills review test capability",
        ToolOrigin::BuiltIn,
        ToolRisk::ReadOnly,
        BTreeSet::from([ToolPermission::ReadConversation]),
        ToolSchema::Null,
        ToolSchema::Boolean,
        5_000,
        128,
        128,
        true,
    )
    .expect("fixture tool manifest is valid");
    let mut registry = ToolRegistry::new();
    registry
        .register(manifest)
        .expect("fixture tool ID is unique");
    let dispatcher = ToolDispatcher::new(
        registry,
        ToolPolicyEngine::new(),
        ToolApprovalLedger::new(),
        Arc::new(ReviewFixtureExecutor),
        Arc::new(ReviewFixtureAudit),
    );

    let runtime = ApplicationRuntime::start().with_tool_dispatcher(dispatcher);
    let files = BTreeMap::from([(
        "SKILL.md".to_owned(),
        "# Document Summary\nDeclarative test instructions only.".to_owned(),
    )]);
    let content_hash = SkillPackage::compute_content_hash(&files);
    let skill_manifest = format!(
        r#"{{"schema_version":1,"id":"document-summary","version":"1.0.0","name":"Document Summary","description":"Summarizes selected documents.","author":"Capri test fixture","license":"MIT","origin":"local","sha256":"{}","capabilities":[{{"tool_id":"text-metrics","tool_version":"1.0.0"}}],"dependencies":[]}}"#,
        content_hash
    );
    runtime
        .skill_service()
        .expect("fixture runtime composes the Skill service")
        .import(&skill_manifest, files)
        .expect("benign Markdown Skill imports inactive");
    runtime
}
