//! Inventário local de ferramentas descobertas em servidores MCP.
//!
//! A descoberta cria entradas pendentes. A aprovação é local, vinculada à
//! revisão do servidor e ao fingerprint exato do conteúdo remoto; não concede
//! permissões nem autoriza execução.

use crate::mcp::{McpServerId, McpServerRegistration, McpServerState};
use crate::tools::{ToolId, ToolSchema};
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
    ReviewRequired,
    UnsupportedInputSchema,
    InvalidLocalToolId,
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
        // A present-but-empty description has no semantic content. Canonicalize
        // it to None so old persisted fingerprints remain stable.
        let description = description.filter(|value| !value.is_empty());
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

    /// Converts the remote input schema only after a current local review.
    ///
    /// This intentionally supports a strict JSON Schema subset. Unknown
    /// keywords and constructs the local ToolSchema cannot represent fail
    /// closed; a review never grants permissions or enables execution.
    pub fn reviewed_input_schema(
        &self,
        server: &McpServerRegistration,
    ) -> Result<ToolSchema, McpDiscoveredToolFailure> {
        if !self.is_approved_for(server) {
            return Err(McpDiscoveredToolFailure::ReviewRequired);
        }
        let value: Value = serde_json::from_str(&self.input_schema_json)
            .map_err(|_| McpDiscoveredToolFailure::InvalidInputSchema)?;
        let schema = parse_supported_schema(&value, 0)?;
        if !matches!(&schema, ToolSchema::Object { .. }) {
            return Err(McpDiscoveredToolFailure::UnsupportedInputSchema);
        }
        Ok(schema)
    }

    /// Returns a stable local identifier only for a tool approved against the
    /// current server revision. Remote metadata never supplies permissions,
    /// risk, a manifest, or an executor.
    pub fn reviewed_local_tool_id(
        &self,
        server: &McpServerRegistration,
    ) -> Result<ToolId, McpDiscoveredToolFailure> {
        if !self.is_approved_for(server) {
            return Err(McpDiscoveredToolFailure::ReviewRequired);
        }

        let server_id = self.server_id.as_str().as_bytes();
        let remote_name = self.remote_name.as_bytes();
        let mut hasher = Sha256::new();
        hasher.update(b"capri:mcp-tool-id:v1\\0");
        hasher.update((server_id.len() as u64).to_be_bytes());
        hasher.update(server_id);
        hasher.update((remote_name.len() as u64).to_be_bytes());
        hasher.update(remote_name);
        let digest = hasher.finalize();

        let hex = b"0123456789abcdef";
        let mut suffix = String::with_capacity(24);
        for byte in digest.iter().take(12) {
            suffix.push(hex[usize::from(byte >> 4)] as char);
            suffix.push(hex[usize::from(byte & 0x0f)] as char);
        }

        // server ID is bounded to 64 ASCII bytes; with the 96-bit digest this
        // remains below ToolId's 96-byte maximum.
        let value = format!("mcp-{}-{suffix}", self.server_id.as_str());
        ToolId::new(value).map_err(|_| McpDiscoveredToolFailure::InvalidLocalToolId)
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

fn parse_supported_schema(
    value: &Value,
    depth: usize,
) -> Result<ToolSchema, McpDiscoveredToolFailure> {
    if depth > MAX_SCHEMA_DEPTH {
        return Err(McpDiscoveredToolFailure::UnsupportedInputSchema);
    }
    let object = value
        .as_object()
        .ok_or(McpDiscoveredToolFailure::UnsupportedInputSchema)?;

    for key in ["description", "title"] {
        if object.get(key).is_some_and(|value| {
            value
                .as_str()
                .is_none_or(|text| text.len() > MAX_REMOTE_TOOL_DESCRIPTION_BYTES)
        }) {
            return Err(McpDiscoveredToolFailure::UnsupportedInputSchema);
        }
    }
    if object
        .get("$schema")
        .is_some_and(|value| value.as_str() != Some("https://json-schema.org/draft/2020-12/schema"))
    {
        return Err(McpDiscoveredToolFailure::UnsupportedInputSchema);
    }

    let kind = object
        .get("type")
        .and_then(Value::as_str)
        .ok_or(McpDiscoveredToolFailure::UnsupportedInputSchema)?;

    let common = ["type", "description", "title", "$schema"];
    let allowed = |specific: &[&str]| {
        object
            .keys()
            .all(|key| common.contains(&key.as_str()) || specific.contains(&key.as_str()))
    };

    match kind {
        "object" => {
            if !allowed(&["properties", "required", "additionalProperties"])
                || object.get("additionalProperties") != Some(&Value::Bool(false))
            {
                return Err(McpDiscoveredToolFailure::UnsupportedInputSchema);
            }

            let mut properties = std::collections::BTreeMap::new();
            if let Some(raw_properties) = object.get("properties") {
                let raw_properties = raw_properties
                    .as_object()
                    .ok_or(McpDiscoveredToolFailure::UnsupportedInputSchema)?;
                if raw_properties.len() > MAX_SCHEMA_OBJECT_FIELDS {
                    return Err(McpDiscoveredToolFailure::UnsupportedInputSchema);
                }
                for (name, raw_schema) in raw_properties {
                    let schema = parse_supported_schema(raw_schema, depth + 1)?;
                    properties.insert(name.clone(), schema);
                }
            }

            let mut required = std::collections::BTreeSet::new();
            if let Some(raw_required) = object.get("required") {
                let raw_required = raw_required
                    .as_array()
                    .ok_or(McpDiscoveredToolFailure::UnsupportedInputSchema)?;
                if raw_required.len() > MAX_SCHEMA_OBJECT_FIELDS {
                    return Err(McpDiscoveredToolFailure::UnsupportedInputSchema);
                }
                for raw_name in raw_required {
                    let name = raw_name
                        .as_str()
                        .ok_or(McpDiscoveredToolFailure::UnsupportedInputSchema)?;
                    if !properties.contains_key(name) || !required.insert(name.to_owned()) {
                        return Err(McpDiscoveredToolFailure::UnsupportedInputSchema);
                    }
                }
            }
            Ok(ToolSchema::Object {
                properties,
                required,
                allow_additional_properties: false,
            })
        }
        "array" => {
            if !allowed(&["items", "maxItems"]) {
                return Err(McpDiscoveredToolFailure::UnsupportedInputSchema);
            }
            let items = parse_supported_schema(
                object
                    .get("items")
                    .ok_or(McpDiscoveredToolFailure::UnsupportedInputSchema)?,
                depth + 1,
            )?;
            let max_items = match object.get("maxItems") {
                Some(value) => usize::try_from(
                    value
                        .as_u64()
                        .ok_or(McpDiscoveredToolFailure::UnsupportedInputSchema)?,
                )
                .map_err(|_| McpDiscoveredToolFailure::UnsupportedInputSchema)?,
                None => MAX_SCHEMA_ARRAY_ITEMS,
            };
            if max_items > MAX_SCHEMA_ARRAY_ITEMS {
                return Err(McpDiscoveredToolFailure::UnsupportedInputSchema);
            }
            Ok(ToolSchema::Array {
                items: Box::new(items),
                max_items,
            })
        }
        "string" => {
            if !allowed(&["maxLength"]) {
                return Err(McpDiscoveredToolFailure::UnsupportedInputSchema);
            }
            let max_length = match object.get("maxLength") {
                Some(value) => usize::try_from(
                    value
                        .as_u64()
                        .ok_or(McpDiscoveredToolFailure::UnsupportedInputSchema)?,
                )
                .map_err(|_| McpDiscoveredToolFailure::UnsupportedInputSchema)?,
                None => MAX_SCHEMA_STRING_BYTES,
            };
            if max_length > MAX_SCHEMA_STRING_BYTES {
                return Err(McpDiscoveredToolFailure::UnsupportedInputSchema);
            }
            Ok(ToolSchema::String { max_length })
        }
        "integer" => {
            if !allowed(&["minimum", "maximum"]) {
                return Err(McpDiscoveredToolFailure::UnsupportedInputSchema);
            }
            let minimum = match object.get("minimum") {
                Some(value) => Some(
                    value
                        .as_i64()
                        .ok_or(McpDiscoveredToolFailure::UnsupportedInputSchema)?,
                ),
                None => None,
            };
            let maximum = match object.get("maximum") {
                Some(value) => Some(
                    value
                        .as_i64()
                        .ok_or(McpDiscoveredToolFailure::UnsupportedInputSchema)?,
                ),
                None => None,
            };
            if minimum.zip(maximum).is_some_and(|(min, max)| min > max) {
                return Err(McpDiscoveredToolFailure::UnsupportedInputSchema);
            }
            Ok(ToolSchema::Integer { minimum, maximum })
        }
        "boolean" => {
            if !allowed(&[]) {
                return Err(McpDiscoveredToolFailure::UnsupportedInputSchema);
            }
            Ok(ToolSchema::Boolean)
        }
        "null" => {
            if !allowed(&[]) {
                return Err(McpDiscoveredToolFailure::UnsupportedInputSchema);
            }
            Ok(ToolSchema::Null)
        }
        _ => Err(McpDiscoveredToolFailure::UnsupportedInputSchema),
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

/// Bounded metadata entry for an MCP resource. It never stores resource contents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpDiscoveredResource {
    server_id: McpServerId,
    server_revision: u64,
    uri: String,
    name: String,
    title: Option<String>,
    description: Option<String>,
    mime_type: Option<String>,
    size_hint: Option<u64>,
    content_fingerprint: String,
    revision: u64,
    review_state: McpToolReviewState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpDiscoveredResourceFailure {
    InvalidServerRevision,
    InvalidUri,
    InvalidName,
    InvalidMetadata,
    InvalidRevision,
    InvalidReviewState,
    ContentMismatch,
    RevisionConflict,
    ReviewRequired,
}

const MAX_RESOURCE_URI_BYTES: usize = 2_048;
const MAX_RESOURCE_NAME_BYTES: usize = 128;
const MAX_RESOURCE_METADATA_BYTES: usize = 2_048;
const MAX_RESOURCE_MIME_TYPE_BYTES: usize = 128;

impl McpDiscoveredResource {
    #[allow(clippy::too_many_arguments)]
    pub fn new_pending(
        server_id: McpServerId,
        server_revision: u64,
        uri: impl Into<String>,
        name: impl Into<String>,
        title: Option<String>,
        description: Option<String>,
        mime_type: Option<String>,
        size_hint: Option<u64>,
    ) -> Result<Self, McpDiscoveredResourceFailure> {
        if server_revision == 0 {
            return Err(McpDiscoveredResourceFailure::InvalidServerRevision);
        }

        let uri = uri.into();
        let parsed_uri =
            url::Url::parse(&uri).map_err(|_| McpDiscoveredResourceFailure::InvalidUri)?;
        if uri.trim() != uri
            || uri.len() > MAX_RESOURCE_URI_BYTES
            || uri.chars().any(char::is_control)
            || parsed_uri.scheme().is_empty()
            || !parsed_uri.username().is_empty()
            || parsed_uri.password().is_some()
        {
            return Err(McpDiscoveredResourceFailure::InvalidUri);
        }

        let name = name.into();
        if name.trim().is_empty()
            || name.trim() != name
            || name.len() > MAX_RESOURCE_NAME_BYTES
            || name.chars().any(char::is_control)
        {
            return Err(McpDiscoveredResourceFailure::InvalidName);
        }

        let title = title.filter(|value| !value.is_empty());
        let description = description.filter(|value| !value.is_empty());
        let mime_type = mime_type.filter(|value| !value.is_empty());
        if title.as_ref().is_some_and(|value| {
            value.len() > MAX_RESOURCE_METADATA_BYTES || value.chars().any(char::is_control)
        }) || description.as_ref().is_some_and(|value| {
            value.len() > MAX_RESOURCE_METADATA_BYTES || value.chars().any(char::is_control)
        }) || mime_type.as_ref().is_some_and(|value| {
            value.len() > MAX_RESOURCE_MIME_TYPE_BYTES
                || value.chars().any(char::is_control)
                || !value.contains('/')
        }) {
            return Err(McpDiscoveredResourceFailure::InvalidMetadata);
        }

        if size_hint.is_some_and(|size| size > i64::MAX as u64) {
            return Err(McpDiscoveredResourceFailure::InvalidMetadata);
        }

        let content_fingerprint = resource_content_fingerprint(
            &uri,
            &name,
            title.as_deref(),
            description.as_deref(),
            mime_type.as_deref(),
            size_hint,
        );
        Ok(Self {
            server_id,
            server_revision,
            uri,
            name,
            title,
            description,
            mime_type,
            size_hint,
            content_fingerprint,
            revision: 1,
            review_state: McpToolReviewState::Pending,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn from_persisted(
        server_id: McpServerId,
        server_revision: u64,
        uri: impl Into<String>,
        name: impl Into<String>,
        title: Option<String>,
        description: Option<String>,
        mime_type: Option<String>,
        size_hint: Option<u64>,
        fingerprint: impl Into<String>,
        revision: u64,
        review_state: McpToolReviewState,
    ) -> Result<Self, McpDiscoveredResourceFailure> {
        if revision == 0 {
            return Err(McpDiscoveredResourceFailure::InvalidRevision);
        }
        let mut resource = Self::new_pending(
            server_id,
            server_revision,
            uri,
            name,
            title,
            description,
            mime_type,
            size_hint,
        )?;
        if resource.content_fingerprint != fingerprint.into() {
            return Err(McpDiscoveredResourceFailure::ContentMismatch);
        }
        resource.revision = revision;
        resource.review_state = review_state;
        Ok(resource)
    }

    /// Preserves review only while every resource metadata field remains identical.
    pub fn refreshed(&self, candidate: Self) -> Result<Self, McpDiscoveredResourceFailure> {
        if self.server_id != candidate.server_id || self.uri != candidate.uri {
            return Err(McpDiscoveredResourceFailure::ContentMismatch);
        }
        if self.server_revision == candidate.server_revision
            && self.content_fingerprint == candidate.content_fingerprint
        {
            return Ok(self.clone());
        }
        let revision = self
            .revision
            .checked_add(1)
            .ok_or(McpDiscoveredResourceFailure::InvalidRevision)?;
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
    ) -> Result<Self, McpDiscoveredResourceFailure> {
        if self.revision != expected_revision || self.content_fingerprint != expected_fingerprint {
            return Err(McpDiscoveredResourceFailure::RevisionConflict);
        }
        if self.review_state != McpToolReviewState::Pending {
            return Err(McpDiscoveredResourceFailure::InvalidReviewState);
        }
        let revision = self
            .revision
            .checked_add(1)
            .ok_or(McpDiscoveredResourceFailure::InvalidRevision)?;
        Ok(Self {
            revision,
            review_state: match decision {
                McpToolReviewDecision::Approve => McpToolReviewState::Approved,
                McpToolReviewDecision::Reject => McpToolReviewState::Rejected,
            },
            ..self.clone()
        })
    }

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
    pub fn uri(&self) -> &str {
        &self.uri
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }
    pub fn mime_type(&self) -> Option<&str> {
        self.mime_type.as_deref()
    }
    pub const fn size_hint(&self) -> Option<u64> {
        self.size_hint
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

fn resource_content_fingerprint(
    uri: &str,
    name: &str,
    title: Option<&str>,
    description: Option<&str>,
    mime_type: Option<&str>,
    size_hint: Option<u64>,
) -> String {
    let mut digest = Sha256::new();
    let size_bytes = size_hint.unwrap_or_default().to_be_bytes();
    for value in [
        uri.as_bytes(),
        name.as_bytes(),
        title.unwrap_or("").as_bytes(),
        description.unwrap_or("").as_bytes(),
        mime_type.unwrap_or("").as_bytes(),
        size_bytes.as_slice(),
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

    fn candidate_with_description(
        server: &McpServerRegistration,
        description: Option<&str>,
    ) -> McpDiscoveredTool {
        McpDiscoveredTool::new_pending(
            server.id().clone(),
            server.revision(),
            "search",
            description.map(str::to_owned),
            r#"{"type":"object","properties":{"query":{"type":"string"}},"required":["query"],"additionalProperties":false}"#,
        )
        .unwrap()
    }

    fn candidate(server: &McpServerRegistration, description: &str) -> McpDiscoveredTool {
        candidate_with_description(server, Some(description))
    }

    #[test]
    fn empty_descriptions_are_canonicalized_to_absent_without_invalidating_review() {
        let server = server();
        let without_description = candidate_with_description(&server, None);
        let with_empty_description = candidate_with_description(&server, Some(""));

        assert_eq!(with_empty_description.description(), None);
        assert_eq!(
            without_description.content_fingerprint(),
            with_empty_description.content_fingerprint()
        );

        let approved = without_description
            .reviewed(
                without_description.revision(),
                without_description.content_fingerprint(),
                McpToolReviewDecision::Approve,
            )
            .unwrap();
        let refreshed = approved.refreshed(with_empty_description).unwrap();

        assert_eq!(refreshed.review_state(), McpToolReviewState::Approved);
        assert_eq!(refreshed.revision(), approved.revision());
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
    fn schema_conversion_requires_current_approval_and_accepts_only_bounded_subset() {
        let server = server();
        let pending = McpDiscoveredTool::new_pending(
            server.id().clone(),
            server.revision(),
            "search",
            Some("Search".to_owned()),
            r#"{"type":"object","properties":{"query":{"type":"string","maxLength":200},"page":{"type":"integer","minimum":1,"maximum":10},"tags":{"type":"array","items":{"type":"string","maxLength":32},"maxItems":8}},"required":["query"],"additionalProperties":false}"#,
        )
        .unwrap();
        assert_eq!(
            pending.reviewed_input_schema(&server),
            Err(McpDiscoveredToolFailure::ReviewRequired)
        );
        let approved = pending
            .reviewed(
                pending.revision(),
                pending.content_fingerprint(),
                McpToolReviewDecision::Approve,
            )
            .unwrap();
        let schema = approved.reviewed_input_schema(&server).unwrap();
        assert_eq!(
            schema,
            ToolSchema::Object {
                properties: std::collections::BTreeMap::from([
                    ("query".to_owned(), ToolSchema::String { max_length: 200 }),
                    (
                        "page".to_owned(),
                        ToolSchema::Integer {
                            minimum: Some(1),
                            maximum: Some(10)
                        }
                    ),
                    (
                        "tags".to_owned(),
                        ToolSchema::Array {
                            items: Box::new(ToolSchema::String { max_length: 32 }),
                            max_items: 8,
                        }
                    ),
                ]),
                required: std::collections::BTreeSet::from(["query".to_owned()]),
                allow_additional_properties: false,
            }
        );
    }

    #[test]
    fn schema_conversion_rejects_unrepresentable_or_permissive_constructs() {
        let server = server();
        for schema in [
            r#"{"type":"object","properties":{"value":{"type":"number"}},"additionalProperties":false}"#,
            r#"{"type":"object","properties":{},"additionalProperties":true}"#,
            r##"{"type":"object","properties":{"value":{"$ref":"#/definitions/value"}},"additionalProperties":false}"##,
            r#"{"type":"object","properties":{"value":{"type":"string","pattern":"[a-z]+"}},"additionalProperties":false}"#,
            r#"{"type":"object","properties":{"value":{"type":"string","maxLength":9000}},"additionalProperties":false}"#,
            r#"{"type":"array","items":{"type":"string"}}"#,
        ] {
            let pending = McpDiscoveredTool::new_pending(
                server.id().clone(),
                server.revision(),
                "search",
                None,
                schema,
            )
            .unwrap();
            let approved = pending
                .reviewed(
                    pending.revision(),
                    pending.content_fingerprint(),
                    McpToolReviewDecision::Approve,
                )
                .unwrap();
            assert_eq!(
                approved.reviewed_input_schema(&server),
                Err(McpDiscoveredToolFailure::UnsupportedInputSchema),
                "accepted unsupported schema {schema}"
            );
        }
    }

    #[test]
    fn schema_approval_is_invalidated_after_server_revision_changes() {
        let server = server();
        let pending = candidate(&server, "Search");
        let approved = pending
            .reviewed(
                pending.revision(),
                pending.content_fingerprint(),
                McpToolReviewDecision::Approve,
            )
            .unwrap();
        let edited = server
            .edited_disabled(
                "Research",
                crate::mcp::McpServerEndpoint::parse("https://other.example.com/rpc").unwrap(),
            )
            .unwrap();
        assert_eq!(
            approved.reviewed_input_schema(&edited),
            Err(McpDiscoveredToolFailure::ReviewRequired)
        );
    }

    #[test]
    fn reviewed_local_tool_id_is_namespaced_stable_and_bounded() {
        let server = server();
        let pending = candidate(&server, "Search the web");
        assert_eq!(
            pending.reviewed_local_tool_id(&server),
            Err(McpDiscoveredToolFailure::ReviewRequired)
        );
        let approved = pending
            .reviewed(
                pending.revision(),
                pending.content_fingerprint(),
                McpToolReviewDecision::Approve,
            )
            .unwrap();
        let id = approved.reviewed_local_tool_id(&server).unwrap();
        assert!(id.as_str().starts_with("mcp-research-"));
        assert!(id.as_str().len() <= 96);
        assert_eq!(id, approved.reviewed_local_tool_id(&server).unwrap());

        let other_server = McpServerRegistration::new_disabled(
            McpServerId::new("other").unwrap(),
            "Other",
            McpServerEndpoint::parse("https://mcp.example.com/rpc").unwrap(),
        )
        .unwrap();
        let other_pending = McpDiscoveredTool::new_pending(
            other_server.id().clone(),
            other_server.revision(),
            "search",
            Some("Search the web".to_owned()),
            r#"{"type":"object","additionalProperties":false}"#,
        )
        .unwrap();
        let other_approved = other_pending
            .reviewed(
                other_pending.revision(),
                other_pending.content_fingerprint(),
                McpToolReviewDecision::Approve,
            )
            .unwrap();
        assert_ne!(
            id,
            other_approved
                .reviewed_local_tool_id(&other_server)
                .unwrap()
        );

        let different_name = McpDiscoveredTool::new_pending(
            server.id().clone(),
            server.revision(),
            "lookup",
            Some("Search the web".to_owned()),
            r#"{"type":"object","additionalProperties":false}"#,
        )
        .unwrap();
        let different_name = different_name
            .reviewed(
                different_name.revision(),
                different_name.content_fingerprint(),
                McpToolReviewDecision::Approve,
            )
            .unwrap();
        assert_ne!(id, different_name.reviewed_local_tool_id(&server).unwrap());
    }

    #[test]
    fn reviewed_local_tool_id_rejects_stale_server_revision() {
        let server = server();
        let pending = candidate(&server, "Search the web");
        let approved = pending
            .reviewed(
                pending.revision(),
                pending.content_fingerprint(),
                McpToolReviewDecision::Approve,
            )
            .unwrap();
        let edited_server = server
            .edited_disabled(
                "Research",
                McpServerEndpoint::parse("https://other.example.com/rpc").unwrap(),
            )
            .unwrap();
        assert_eq!(
            approved.reviewed_local_tool_id(&edited_server),
            Err(McpDiscoveredToolFailure::ReviewRequired)
        );
    }

    #[test]
    fn resource_metadata_is_bounded_pending_and_review_is_invalidated_on_change() {
        let server = server();
        let resource = McpDiscoveredResource::new_pending(
            server.id().clone(),
            server.revision(),
            "capri://docs/overview",
            "overview",
            Some("Overview".to_owned()),
            Some("Untrusted metadata".to_owned()),
            Some("text/markdown".to_owned()),
            Some(1024),
        )
        .unwrap();
        assert_eq!(resource.review_state(), McpToolReviewState::Pending);
        assert!(!resource.is_approved_for(&server));

        let approved = resource
            .reviewed(
                resource.revision(),
                resource.content_fingerprint(),
                McpToolReviewDecision::Approve,
            )
            .unwrap();
        assert!(approved.is_approved_for(&server));

        let unchanged = approved
            .refreshed(
                McpDiscoveredResource::new_pending(
                    server.id().clone(),
                    server.revision(),
                    "capri://docs/overview",
                    "overview",
                    Some("Overview".to_owned()),
                    Some("Untrusted metadata".to_owned()),
                    Some("text/markdown".to_owned()),
                    Some(1024),
                )
                .unwrap(),
            )
            .unwrap();
        assert_eq!(unchanged.review_state(), McpToolReviewState::Approved);

        let changed = unchanged
            .refreshed(
                McpDiscoveredResource::new_pending(
                    server.id().clone(),
                    server.revision(),
                    "capri://docs/overview",
                    "overview",
                    Some("Changed title".to_owned()),
                    Some("Untrusted metadata".to_owned()),
                    Some("text/markdown".to_owned()),
                    Some(1024),
                )
                .unwrap(),
            )
            .unwrap();
        assert_eq!(changed.review_state(), McpToolReviewState::Pending);
        assert_eq!(changed.revision(), unchanged.revision() + 1);
        assert_ne!(
            changed.content_fingerprint(),
            unchanged.content_fingerprint()
        );
    }

    #[test]
    fn resource_metadata_rejects_credentials_and_oversized_values() {
        let server = server();
        assert_eq!(
            McpDiscoveredResource::new_pending(
                server.id().clone(),
                server.revision(),
                "https://user:password@example.test/private",
                "secret",
                None,
                None,
                Some("text/plain".to_owned()),
                None,
            ),
            Err(McpDiscoveredResourceFailure::InvalidUri)
        );
        assert_eq!(
            McpDiscoveredResource::new_pending(
                server.id().clone(),
                server.revision(),
                "capri://docs/overview",
                "x".repeat(129),
                None,
                None,
                None,
                None,
            ),
            Err(McpDiscoveredResourceFailure::InvalidName)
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
