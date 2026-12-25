//! Política local explícita para uma ferramenta MCP revisada.
//!
//! Este registro nunca é criado a partir dos metadados remotos. Risco,
//! permissões e limites são escolhas locais obrigatórias e ficam vinculados
//! à identidade/revisão exatas do servidor e da ferramenta aprovados.

use crate::mcp::McpServerId;
use crate::tools::{ToolId, ToolPermission, ToolRisk};
use std::collections::BTreeSet;

pub const MAX_MCP_POLICY_TIMEOUT_MS: u32 = 120_000;
pub const MAX_MCP_POLICY_INPUT_BYTES: usize = 1_048_576;
pub const MAX_MCP_POLICY_OUTPUT_BYTES: usize = 1_048_576;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpToolExecutionPolicyFailure {
    InvalidServerRevision,
    InvalidEntryRevision,
    InvalidPolicyRevision,
    InvalidRemoteName,
    InvalidFingerprint,
    InvalidToolId,
    EmptyPermissions,
    ReadOnlyMutationPermission,
    InvalidTimeout,
    InvalidInputLimit,
    InvalidOutputLimit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpToolExecutionPolicy {
    server_id: McpServerId,
    server_revision: u64,
    remote_name: String,
    entry_revision: u64,
    content_fingerprint: String,
    tool_id: ToolId,
    revision: u64,
    risk: ToolRisk,
    permissions: BTreeSet<ToolPermission>,
    timeout_ms: u32,
    max_input_bytes: usize,
    max_output_bytes: usize,
    supports_cancellation: bool,
}

impl McpToolExecutionPolicy {
    #[allow(clippy::too_many_arguments)]
    pub fn new_local(
        server_id: McpServerId,
        server_revision: u64,
        remote_name: impl Into<String>,
        entry_revision: u64,
        content_fingerprint: impl Into<String>,
        tool_id: ToolId,
        revision: u64,
        risk: ToolRisk,
        permissions: BTreeSet<ToolPermission>,
        timeout_ms: u32,
        max_input_bytes: usize,
        max_output_bytes: usize,
        supports_cancellation: bool,
    ) -> Result<Self, McpToolExecutionPolicyFailure> {
        if server_revision == 0 || server_revision > i64::MAX as u64 {
            return Err(McpToolExecutionPolicyFailure::InvalidServerRevision);
        }
        if entry_revision == 0 || entry_revision > i64::MAX as u64 {
            return Err(McpToolExecutionPolicyFailure::InvalidEntryRevision);
        }
        if revision == 0 || revision > i64::MAX as u64 {
            return Err(McpToolExecutionPolicyFailure::InvalidPolicyRevision);
        }

        let remote_name = remote_name.into();
        if remote_name.trim().is_empty()
            || remote_name.len() > 128
            || remote_name.trim() != remote_name
            || remote_name.chars().any(char::is_control)
        {
            return Err(McpToolExecutionPolicyFailure::InvalidRemoteName);
        }

        let content_fingerprint = content_fingerprint.into();
        if content_fingerprint.len() != 64
            || !content_fingerprint
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(McpToolExecutionPolicyFailure::InvalidFingerprint);
        }

        let prefix = format!("mcp-{}-", server_id.as_str());
        let tool_id_value = tool_id.as_str();
        let suffix = tool_id_value.strip_prefix(&prefix).unwrap_or_default();
        if suffix.len() != 24
            || !suffix
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(McpToolExecutionPolicyFailure::InvalidToolId);
        }

        if permissions.is_empty() {
            return Err(McpToolExecutionPolicyFailure::EmptyPermissions);
        }
        if risk == ToolRisk::ReadOnly
            && permissions.iter().any(|permission| {
                matches!(
                    permission,
                    ToolPermission::WriteWorkspace
                        | ToolPermission::ClipboardWrite
                        | ToolPermission::DesktopInteract
                )
            })
        {
            return Err(McpToolExecutionPolicyFailure::ReadOnlyMutationPermission);
        }
        if timeout_ms == 0 || timeout_ms > MAX_MCP_POLICY_TIMEOUT_MS {
            return Err(McpToolExecutionPolicyFailure::InvalidTimeout);
        }
        if max_input_bytes == 0 || max_input_bytes > MAX_MCP_POLICY_INPUT_BYTES {
            return Err(McpToolExecutionPolicyFailure::InvalidInputLimit);
        }
        if max_output_bytes == 0 || max_output_bytes > MAX_MCP_POLICY_OUTPUT_BYTES {
            return Err(McpToolExecutionPolicyFailure::InvalidOutputLimit);
        }

        Ok(Self {
            server_id,
            server_revision,
            remote_name,
            entry_revision,
            content_fingerprint,
            tool_id,
            revision,
            risk,
            permissions,
            timeout_ms,
            max_input_bytes,
            max_output_bytes,
            supports_cancellation,
        })
    }

    pub fn is_bound_to(
        &self,
        server_id: &McpServerId,
        server_revision: u64,
        remote_name: &str,
        entry_revision: u64,
        content_fingerprint: &str,
        tool_id: &ToolId,
    ) -> bool {
        self.server_id == *server_id
            && self.server_revision == server_revision
            && self.remote_name == remote_name
            && self.entry_revision == entry_revision
            && self.content_fingerprint == content_fingerprint
            && self.tool_id == *tool_id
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
    pub const fn entry_revision(&self) -> u64 {
        self.entry_revision
    }
    pub fn content_fingerprint(&self) -> &str {
        &self.content_fingerprint
    }
    pub fn tool_id(&self) -> &ToolId {
        &self.tool_id
    }
    pub const fn revision(&self) -> u64 {
        self.revision
    }
    pub const fn risk(&self) -> ToolRisk {
        self.risk
    }
    pub fn permissions(&self) -> &BTreeSet<ToolPermission> {
        &self.permissions
    }
    pub const fn timeout_ms(&self) -> u32 {
        self.timeout_ms
    }
    pub const fn max_input_bytes(&self) -> usize {
        self.max_input_bytes
    }
    pub const fn max_output_bytes(&self) -> usize {
        self.max_output_bytes
    }
    pub const fn supports_cancellation(&self) -> bool {
        self.supports_cancellation
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity() -> (McpServerId, ToolId) {
        (
            McpServerId::new("research").unwrap(),
            ToolId::new("mcp-research-0123456789abcdef01234567").unwrap(),
        )
    }

    #[test]
    fn local_policy_requires_explicit_permissions_and_bounded_limits() {
        let (server_id, tool_id) = identity();
        let policy = McpToolExecutionPolicy::new_local(
            server_id.clone(),
            1,
            "search",
            2,
            "a".repeat(64),
            tool_id,
            1,
            ToolRisk::ReadOnly,
            BTreeSet::from([ToolPermission::NetworkAccess]),
            5_000,
            16_384,
            8_192,
            true,
        )
        .unwrap();
        assert_eq!(policy.server_id(), &server_id);
        assert_eq!(policy.risk(), ToolRisk::ReadOnly);
        assert!(
            policy
                .permissions()
                .contains(&ToolPermission::NetworkAccess)
        );
    }

    #[test]
    fn local_policy_rejects_empty_or_mutating_read_only_permissions() {
        let (server_id, tool_id) = identity();
        let base = || {
            McpToolExecutionPolicy::new_local(
                server_id.clone(),
                1,
                "search",
                2,
                "a".repeat(64),
                tool_id.clone(),
                1,
                ToolRisk::ReadOnly,
                BTreeSet::from([ToolPermission::NetworkAccess]),
                5_000,
                16_384,
                8_192,
                true,
            )
        };
        assert_eq!(
            McpToolExecutionPolicy::new_local(
                server_id.clone(),
                1,
                "search",
                2,
                "a".repeat(64),
                tool_id.clone(),
                1,
                ToolRisk::ReadOnly,
                BTreeSet::new(),
                5_000,
                16_384,
                8_192,
                true,
            ),
            Err(McpToolExecutionPolicyFailure::EmptyPermissions)
        );
        assert_eq!(
            McpToolExecutionPolicy::new_local(
                server_id.clone(),
                1,
                "search",
                2,
                "a".repeat(64),
                tool_id.clone(),
                1,
                ToolRisk::ReadOnly,
                BTreeSet::from([ToolPermission::WriteWorkspace]),
                5_000,
                16_384,
                8_192,
                true,
            ),
            Err(McpToolExecutionPolicyFailure::ReadOnlyMutationPermission)
        );
        assert!(base().is_ok());
    }

    #[test]
    fn local_policy_rejects_bad_tool_namespace_fingerprint_and_limits() {
        let (server_id, tool_id) = identity();
        assert_eq!(
            McpToolExecutionPolicy::new_local(
                server_id.clone(),
                1,
                "search",
                2,
                "A".repeat(64),
                tool_id.clone(),
                1,
                ToolRisk::LowRisk,
                BTreeSet::from([ToolPermission::NetworkAccess]),
                5_000,
                16_384,
                8_192,
                true,
            ),
            Err(McpToolExecutionPolicyFailure::InvalidFingerprint)
        );
        assert_eq!(
            McpToolExecutionPolicy::new_local(
                server_id,
                1,
                "search",
                2,
                "a".repeat(64),
                ToolId::new("foreign-tool").unwrap(),
                1,
                ToolRisk::LowRisk,
                BTreeSet::from([ToolPermission::NetworkAccess]),
                5_000,
                16_384,
                8_192,
                true,
            ),
            Err(McpToolExecutionPolicyFailure::InvalidToolId)
        );
    }
}
