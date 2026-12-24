//! Inventário local de ferramentas descobertas em servidores MCP.
//!
//! A descoberta cria entradas pendentes. A aprovação é local, vinculada à
//! revisão do servidor e ao fingerprint exato do conteúdo remoto; não concede
//! permissões nem autoriza execução.

use crate::mcp::{McpServerId, McpServerRegistration, McpServerState};
use serde_json::Value;
use sha2::{Digest, Sha256};

const MAX_REMOTE_TOOL_NAME_BYTES: usize = 128;
const MAX_REMOTE_TOOL_DESCRIPTION_BYTES: usize = 2_048;
const MAX_INPUT_SCHEMA_BYTES: usize = 65_536;
const MAX_SCHEMA_DEPTH: usize = 16;
const MAX_SCHEMA_OBJECT_FIELDS: usize = 128;
const MAX_SCHEMA_ARRAY_ITEMS: usize = 128;
const MAX_SCHEMA_STRING_BYTES: usize = 8_192;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpDiscoveredToolFailure {
    InvalidServerRevision,
    InvalidRemoteName,
    InvalidDescription,
    InvalidInputSchema,
    InvalidRevision,
    InvalidReviewState,
    ContentMismatch,
    RevisionConflict,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpToolReviewState {
    Pending,
    Approved,
    Rejected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpToolReviewDecision {
    Approve,
    Reject,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpDiscoveredTool {
    server_id: McpServerId,
    server_revision: u64,
    remote_name: String,
    description: Option<String>,
    input_schema_json: String,
    content_fingerprint: String,
    revision: u64,
    review_state: McpToolReviewState,
}

impl McpDiscoveredTool {
    pub fn new_pending(
        server_id: McpServerId,
        server_revision: u64,
        remote_name: impl Into<String>,
        description: Option<String>,
        input_schema_json: impl Into<String>,
    ) -> Result<Self, McpDiscoveredToolFailure> {
        if server_revision == 0 {
            return Err(McpDiscoveredToolFailure::InvalidServerRevision);
        }
        let remote_name = remote_name.into();
        if remote_name.trim().is_empty()
            || remote_name.len() > MAX_REMOTE_TOOL_NAME_BYTES
            || remote_name.trim() != remote_name
            || remote_name.chars().any(char::is_control)
        {
            return Err(McpDiscoveredToolFailure::InvalidRemoteName);
        }
        if description.as_ref().is_some_and(|value| {
            value.len() > MAX_REMOTE_TOOL_DESCRIPTION_BYTES || value.chars().any(char::is_control)
        }) {
            return Err(McpDiscoveredToolFailure::InvalidDescription);
        }
        let input_schema_json = input_schema_json.into();
        validate_input_schema(&input_schema_json)?;
        let content_fingerprint =
            content_fingerprint(&remote_name, description.as_deref(), &input_schema_json);
        Ok(Self {
            server_id,
            server_revision,
            remote_name,
            description,
            input_schema_json,
            content_fingerprint,
            revision: 1,
            review_state: McpToolReviewState::Pending,
        })
    }

    /// Rehydrates persisted metadata and verifies the fingerprint before use.
    #[allow(clippy::too_many_arguments)]
    pub fn from_persisted(
        server_id: McpServerId,
        server_revision: u64,
        remote_name: impl Into<String>,
        description: Option<String>,
        input_schema_json: impl Into<String>,
        fingerprint: impl Into<String>,
        revision: u64,
        review_state: McpToolReviewState,
    ) -> Result<Self, McpDiscoveredToolFailure> {
        if revision == 0 {
            return Err(McpDiscoveredToolFailure::InvalidRevision);
        }
        let mut entry = Self::new_pending(
            server_id,
            server_revision,
            remote_name,
            description,
            input_schema_json,
        )?;
        if entry.content_fingerprint != fingerprint.into() {
            return Err(McpDiscoveredToolFailure::ContentMismatch);
        }
        entry.revision = revision;
        entry.review_state = review_state;
        Ok(entry)
    }

    /// Preserves a human decision only when server revision and remote content
    /// are byte-for-byte unchanged. Any difference returns to Pending.
    pub fn refreshed(&self, candidate: Self) -> Result<Self, McpDiscoveredToolFailure> {
        if self.server_id != candidate.server_id || self.remote_name != candidate.remote_name {
            return Err(McpDiscoveredToolFailure::ContentMismatch);
        }
        if self.server_revision == candidate.server_revision
            && self.content_fingerprint == candidate.content_fingerprint
        {
            return Ok(self.clone());
        }
        let revision = self
            .revision
            .checked_add(1)
            .ok_or(McpDiscoveredToolFailure::InvalidRevision)?;
        Ok(Self {
            revision,
            review_state: McpToolReviewState::Pending,
            ..candidate
        })
    }

    pub fn reviewed(
        &self,
        expected_revision: u64,
        expected_fingerprint: &str,
        decision: McpToolReviewDecision,
    ) -> Result<Self, McpDiscoveredToolFailure> {
        if self.revision != expected_revision || self.content_fingerprint != expected_fingerprint {
            return Err(McpDiscoveredToolFailure::RevisionConflict);
        }
        if self.review_state != McpToolReviewState::Pending {
            return Err(McpDiscoveredToolFailure::InvalidReviewState);
        }
        let revision = self
            .revision
            .checked_add(1)
            .ok_or(McpDiscoveredToolFailure::InvalidRevision)?;
        Ok(Self {
            revision,
            review_state: match decision {
                McpToolReviewDecision::Approve => McpToolReviewState::Approved,
                McpToolReviewDecision::Reject => McpToolReviewState::Rejected,
            },
            ..self.clone()
        })
    }

    /// Approval is only current for the exact server revision. A changed
    /// endpoint/configuration or revoked server makes this return false.
    pub fn is_approved_for(&self, server: &McpServerRegistration) -> bool {
        self.review_state == McpToolReviewState::Approved
            && self.server_id == *server.id()
            && self.server_revision == server.revision()
            && server.state() != McpServerState::Revoked
    }

    pub fn server_id(&self) -> &McpServerId {
        &self.server_id
    }
    pub const fn server_revision(&self) -> u64 {
        self.server_revision
    }
    pub fn remote_name(&self) -> &str {
        &self.remote_name
    }
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }
    pub fn input_schema_json(&self) -> &str {
        &self.input_schema_json
    }
    pub fn content_fingerprint(&self) -> &str {
        &self.content_fingerprint
    }
    pub const fn revision(&self) -> u64 {
        self.revision
    }
    pub const fn review_state(&self) -> McpToolReviewState {
        self.review_state
    }
}

fn validate_input_schema(raw: &str) -> Result<(), McpDiscoveredToolFailure> {
    if raw.is_empty() || raw.len() > MAX_INPUT_SCHEMA_BYTES {
        return Err(McpDiscoveredToolFailure::InvalidInputSchema);
    }
    let value: Value =
        serde_json::from_str(raw).map_err(|_| McpDiscoveredToolFailure::InvalidInputSchema)?;
    if !value.is_object() || !schema_value_is_bounded(&value, 0) {
        return Err(McpDiscoveredToolFailure::InvalidInputSchema);
    }
    Ok(())
}

fn schema_value_is_bounded(value: &Value, depth: usize) -> bool {
    if depth > MAX_SCHEMA_DEPTH {
        return false;
    }
    match value {
        Value::Object(values) => {
            values.len() <= MAX_SCHEMA_OBJECT_FIELDS
                && values.iter().all(|(key, value)| {
                    key.len() <= 128
                        && !key.chars().any(char::is_control)
                        && schema_value_is_bounded(value, depth + 1)
                })
        }
        Value::Array(values) => {
            values.len() <= MAX_SCHEMA_ARRAY_ITEMS
                && values
                    .iter()
                    .all(|value| schema_value_is_bounded(value, depth + 1))
        }
        Value::String(value) => {
            value.len() <= MAX_SCHEMA_STRING_BYTES && !value.chars().any(char::is_control)
        }
        Value::Number(_) | Value::Bool(_) | Value::Null => true,
    }
}

fn content_fingerprint(name: &str, description: Option<&str>, schema: &str) -> String {
    let mut digest = Sha256::new();
    for value in [
        name.as_bytes(),
        description.unwrap_or("").as_bytes(),
        schema.as_bytes(),
    ] {
        digest.update((value.len() as u64).to_be_bytes());
        digest.update(value);
    }
    let bytes = digest.finalize();
    let mut rendered = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(&mut rendered, "{byte:02x}");
    }
    rendered
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mcp::{McpServerEndpoint, McpServerId, McpServerRegistration};

    fn server() -> McpServerRegistration {
        McpServerRegistration::new_disabled(
            McpServerId::new("research").unwrap(),
            "Research",
            McpServerEndpoint::parse("https://mcp.example.com/rpc").unwrap(),
        )
        .unwrap()
    }

    fn candidate(server: &McpServerRegistration, description: &str) -> McpDiscoveredTool {
        McpDiscoveredTool::new_pending(
            server.id().clone(),
            server.revision(),
            "search",
            Some(description.to_owned()),
            r#"{"type":"object","properties":{"query":{"type":"string"}},"required":["query"],"additionalProperties":false}"#,
        )
        .unwrap()
    }

    #[test]
    fn discovered_tool_starts_pending_and_does_not_grant_permissions() {
        let server = server();
        let entry = candidate(&server, "Search the web");
        assert_eq!(entry.review_state(), McpToolReviewState::Pending);
        assert!(!entry.is_approved_for(&server));
        assert_eq!(entry.remote_name(), "search");
    }

    #[test]
    fn approval_is_bound_to_server_revision_and_exact_content() {
        let server = server();
        let pending = candidate(&server, "Search the web");
        let approved = pending
            .reviewed(
                pending.revision(),
                pending.content_fingerprint(),
                McpToolReviewDecision::Approve,
            )
            .unwrap();
        assert!(approved.is_approved_for(&server));
        let edited_server = server
            .edited_disabled(
                "Research",
                McpServerEndpoint::parse("https://other.example.com/rpc").unwrap(),
            )
            .unwrap();
        assert!(!approved.is_approved_for(&edited_server));
    }

    #[test]
    fn unchanged_snapshot_preserves_review_but_changed_content_resets_it() {
        let server = server();
        let pending = candidate(&server, "Search the web");
        let approved = pending
            .reviewed(
                pending.revision(),
                pending.content_fingerprint(),
                McpToolReviewDecision::Approve,
            )
            .unwrap();

        let same = approved
            .refreshed(candidate(&server, "Search the web"))
            .unwrap();
        assert_eq!(same.review_state(), McpToolReviewState::Approved);
        assert_eq!(same.revision(), approved.revision());

        let changed = same
            .refreshed(candidate(&server, "Search the internet"))
            .unwrap();
        assert_eq!(changed.review_state(), McpToolReviewState::Pending);
        assert_eq!(changed.revision(), approved.revision() + 1);
        assert_ne!(
            changed.content_fingerprint(),
            approved.content_fingerprint()
        );
    }

    #[test]
    fn refresh_after_server_edit_invalidates_prior_review() {
        let server = server();
        let base = candidate(&server, "Search the web");
        let approved = base
            .reviewed(
                base.revision(),
                base.content_fingerprint(),
                McpToolReviewDecision::Approve,
            )
            .unwrap();
        let edited_server = server
            .edited_disabled(
                "Research",
                McpServerEndpoint::parse("https://other.example.com/rpc").unwrap(),
            )
            .unwrap();
        let refreshed = approved
            .refreshed(
                McpDiscoveredTool::new_pending(
                    edited_server.id().clone(),
                    edited_server.revision(),
                    "search",
                    Some("Search the web".to_owned()),
                    r#"{"type":"object"}"#,
                )
                .unwrap(),
            )
            .unwrap();
        assert_eq!(refreshed.review_state(), McpToolReviewState::Pending);
        assert!(!refreshed.is_approved_for(&edited_server));
    }

    #[test]
    fn malformed_and_oversized_schemas_are_rejected() {
        assert_eq!(
            McpDiscoveredTool::new_pending(
                McpServerId::new("research").unwrap(),
                1,
                "search",
                None,
                "[]"
            ),
            Err(McpDiscoveredToolFailure::InvalidInputSchema)
        );
        assert_eq!(
            McpDiscoveredTool::new_pending(
                McpServerId::new("research").unwrap(),
                1,
                "search",
                None,
                format!(r#"{{"description":"{}"}}"#, "x".repeat(70_000))
            ),
            Err(McpDiscoveredToolFailure::InvalidInputSchema)
        );
    }

    #[test]
    fn persisted_fingerprint_must_match_raw_untrusted_metadata() {
        let server = server();
        let pending = candidate(&server, "Search the web");
        assert_eq!(
            McpDiscoveredTool::from_persisted(
                pending.server_id().clone(),
                pending.server_revision(),
                pending.remote_name(),
                pending.description().map(str::to_owned),
                pending.input_schema_json(),
                "0".repeat(64),
                pending.revision(),
                pending.review_state(),
            ),
            Err(McpDiscoveredToolFailure::ContentMismatch)
        );
    }
}
