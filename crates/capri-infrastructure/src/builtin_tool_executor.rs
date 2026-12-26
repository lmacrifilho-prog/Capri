//! Safe built-in example tool used to exercise the controlled pipeline.
//!
//! The example performs deterministic in-memory text metrics only. It does
//! not read files, access the network, launch processes, or mutate state.

#![forbid(unsafe_code)]

use capri_application::tools::{
    ToolApprovalLedger, ToolAuditSink, ToolCancellation, ToolDispatcher, ToolExecutionFailure,
    ToolExecutor, ToolInvocation, ToolPolicyEngine, ToolRegistry, ToolRegistryFailure,
};
use capri_domain::tools::{
    ToolId, ToolManifest, ToolOrigin, ToolPermission, ToolRisk, ToolSchema, ToolValue,
    ToolValueError, ToolVersion,
};
use std::collections::{BTreeMap, BTreeSet};

pub const TEXT_METRICS_TOOL_ID: &str = "text-metrics";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolRuntimeBuildFailure {
    InvalidManifest,
    DuplicateRegistration,
}

pub fn text_metrics_manifest() -> Result<ToolManifest, ToolValueError> {
    let mut input_properties = BTreeMap::new();
    input_properties.insert("text".to_owned(), ToolSchema::String { max_length: 8_192 });

    let mut output_properties = BTreeMap::new();
    for name in ["byte_count", "character_count", "word_count"] {
        output_properties.insert(
            name.to_owned(),
            ToolSchema::Integer {
                minimum: Some(0),
                maximum: Some(8_192),
            },
        );
    }

    ToolManifest::new(
        ToolId::new(TEXT_METRICS_TOOL_ID)?,
        ToolVersion::new(1, 0, 0),
        "Calculates bounded text metrics without external side effects.",
        ToolOrigin::BuiltIn,
        ToolRisk::ReadOnly,
        BTreeSet::from([ToolPermission::ReadConversation]),
        ToolSchema::Object {
            properties: input_properties,
            required: BTreeSet::from(["text".to_owned()]),
            allow_additional_properties: false,
        },
        ToolSchema::Object {
            properties: output_properties,
            required: BTreeSet::from([
                "byte_count".to_owned(),
                "character_count".to_owned(),
                "word_count".to_owned(),
            ]),
            allow_additional_properties: false,
        },
        2_000,
        16_384,
        1_024,
        true,
    )
}

/// Builds a dispatcher containing only the bounded, read-only text metrics tool.
/// The caller must explicitly grant the required capability in the supplied policy.
pub fn text_metrics_dispatcher(
    policy: ToolPolicyEngine,
    audit: std::sync::Arc<dyn ToolAuditSink>,
) -> Result<ToolDispatcher, ToolRuntimeBuildFailure> {
    let mut registry = ToolRegistry::new();
    registry
        .register(text_metrics_manifest().map_err(|_| ToolRuntimeBuildFailure::InvalidManifest)?)
        .map_err(|error: ToolRegistryFailure| match error {
            ToolRegistryFailure::DuplicateTool => ToolRuntimeBuildFailure::DuplicateRegistration,
            ToolRegistryFailure::McpRequiresGuard => ToolRuntimeBuildFailure::InvalidManifest,
        })?;
    Ok(ToolDispatcher::new(
        registry,
        policy,
        ToolApprovalLedger::new(),
        std::sync::Arc::new(TextMetricsExecutor),
        audit,
    ))
}

#[derive(Debug, Default)]
pub struct TextMetricsExecutor;

impl ToolExecutor for TextMetricsExecutor {
    fn execute(
        &self,
        manifest: &ToolManifest,
        invocation: &ToolInvocation,
        cancellation: &ToolCancellation,
    ) -> Result<ToolValue, ToolExecutionFailure> {
        if cancellation.is_requested() {
            return Err(ToolExecutionFailure::Cancelled);
        }
        if manifest.id().as_str() != TEXT_METRICS_TOOL_ID {
            return Err(ToolExecutionFailure::Failed);
        }

        let ToolValue::Object(input) = invocation.input() else {
            return Err(ToolExecutionFailure::Failed);
        };
        let Some(ToolValue::String(text)) = input.get("text") else {
            return Err(ToolExecutionFailure::Failed);
        };
        if input.len() != 1 {
            return Err(ToolExecutionFailure::Failed);
        }

        let byte_count = i64::try_from(text.len()).map_err(|_| ToolExecutionFailure::Failed)?;
        let character_count =
            i64::try_from(text.chars().count()).map_err(|_| ToolExecutionFailure::Failed)?;
        let word_count = i64::try_from(text.split_whitespace().count())
            .map_err(|_| ToolExecutionFailure::Failed)?;

        Ok(ToolValue::Object(BTreeMap::from([
            ("byte_count".to_owned(), ToolValue::Integer(byte_count)),
            (
                "character_count".to_owned(),
                ToolValue::Integer(character_count),
            ),
            ("word_count".to_owned(), ToolValue::Integer(word_count)),
        ])))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sqlite_tool_audit_sink::SqliteToolAuditSink;
    use capri_application::tools::{
        ToolApprovalLedger, ToolAuditSink, ToolDispatcher, ToolPolicyEngine, ToolPrincipal,
        ToolRegistry,
    };
    use rusqlite::Connection;
    use std::sync::Arc;

    #[test]
    fn safe_builtin_executes_through_policy_dispatcher_and_sqlite_audit() {
        let manifest = text_metrics_manifest().unwrap();
        let tool_id = manifest.id().clone();
        let version = manifest.version();
        let mut registry = ToolRegistry::new();
        registry.register(manifest).unwrap();

        let policy = ToolPolicyEngine::new();
        policy
            .grant(ToolPrincipal::Model, ToolPermission::ReadConversation)
            .unwrap();

        let audit =
            Arc::new(SqliteToolAuditSink::new(Connection::open_in_memory().unwrap()).unwrap());
        let audit_port: Arc<dyn ToolAuditSink> = audit;
        let dispatcher = ToolDispatcher::new(
            registry,
            policy,
            ToolApprovalLedger::new(),
            Arc::new(TextMetricsExecutor),
            audit_port,
        );
        let invocation = ToolInvocation::new(
            tool_id,
            version,
            None,
            ToolValue::Object(BTreeMap::from([(
                "text".to_owned(),
                ToolValue::String("Capri tool".to_owned()),
            )])),
        )
        .unwrap();

        let output = dispatcher
            .dispatch(invocation, None, &ToolCancellation::new())
            .unwrap();
        let ToolValue::Object(values) = output else {
            panic!("expected an object result");
        };
        assert_eq!(values.get("byte_count"), Some(&ToolValue::Integer(10)));
        assert_eq!(values.get("character_count"), Some(&ToolValue::Integer(10)));
        assert_eq!(values.get("word_count"), Some(&ToolValue::Integer(2)));
    }

    #[test]
    fn executor_observes_cooperative_cancellation() {
        let manifest = text_metrics_manifest().unwrap();
        let invocation = ToolInvocation::new(
            manifest.id().clone(),
            manifest.version(),
            None,
            ToolValue::Object(BTreeMap::from([(
                "text".to_owned(),
                ToolValue::String("text".to_owned()),
            )])),
        )
        .unwrap();
        let cancellation = ToolCancellation::new();
        cancellation.request();
        assert_eq!(
            TextMetricsExecutor.execute(&manifest, &invocation, &cancellation),
            Err(ToolExecutionFailure::Cancelled)
        );
    }
}
