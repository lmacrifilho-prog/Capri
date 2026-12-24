//! Identidade e configuração inerte de servidores MCP.
//!
//! Registrar um servidor não conecta à rede, descobre ferramentas nem concede
//! permissões. Toda entrada começa Disabled; ativação exige um gate posterior.

use std::net::IpAddr;
use std::str::FromStr;
use url::Url;

const MAX_SERVER_ID_BYTES: usize = 64;
const MAX_DISPLAY_NAME_BYTES: usize = 120;
const MAX_ENDPOINT_BYTES: usize = 2_048;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpServerValueFailure {
    InvalidId,
    InvalidDisplayName,
    InvalidEndpoint,
    InvalidState,
    InvalidRevision,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct McpServerId(String);

impl McpServerId {
    pub fn new(value: impl Into<String>) -> Result<Self, McpServerValueFailure> {
        let value = value.into();
        if value.is_empty()
            || value.len() > MAX_SERVER_ID_BYTES
            || !value.as_bytes()[0].is_ascii_lowercase()
            || !value
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        {
            return Err(McpServerValueFailure::InvalidId);
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct McpServerEndpoint(String);

impl std::fmt::Debug for McpServerEndpoint {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("McpServerEndpoint([redacted])")
    }
}

impl McpServerEndpoint {
    pub fn parse(value: impl Into<String>) -> Result<Self, McpServerValueFailure> {
        let value = value.into();
        if value.is_empty() || value.len() > MAX_ENDPOINT_BYTES {
            return Err(McpServerValueFailure::InvalidEndpoint);
        }
        let parsed = Url::parse(&value).map_err(|_| McpServerValueFailure::InvalidEndpoint)?;
        if parsed.username() != ""
            || parsed.password().is_some()
            || parsed.query().is_some()
            || parsed.fragment().is_some()
            || parsed.host_str().is_none()
            || parsed.port() == Some(0)
        {
            return Err(McpServerValueFailure::InvalidEndpoint);
        }
        if parsed.scheme() != "https" && parsed.scheme() != "http" {
            return Err(McpServerValueFailure::InvalidEndpoint);
        }

        // Cleartext HTTP is accepted only for explicit loopback configuration.
        // Remote HTTP, including private-network hosts, is rejected.
        if parsed.scheme() == "http" {
            let host = parsed
                .host_str()
                .ok_or(McpServerValueFailure::InvalidEndpoint)?;
            let host = host
                .strip_prefix('[')
                .and_then(|value| value.strip_suffix(']'))
                .unwrap_or(host);
            let loopback_name = host.eq_ignore_ascii_case("localhost")
                || host.to_ascii_lowercase().ends_with(".localhost");
            let loopback_ip = IpAddr::from_str(host).is_ok_and(|address| address.is_loopback());
            if !loopback_name && !loopback_ip {
                return Err(McpServerValueFailure::InvalidEndpoint);
            }
        }

        Ok(Self(parsed.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpServerState {
    Disabled,
    Revoked,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpServerRegistration {
    id: McpServerId,
    display_name: String,
    endpoint: McpServerEndpoint,
    state: McpServerState,
    revision: u64,
}

impl McpServerRegistration {
    pub fn new_disabled(
        id: McpServerId,
        display_name: impl Into<String>,
        endpoint: McpServerEndpoint,
    ) -> Result<Self, McpServerValueFailure> {
        let display_name = display_name.into();
        if display_name.trim().is_empty()
            || display_name.len() > MAX_DISPLAY_NAME_BYTES
            || display_name.trim() != display_name
            || display_name.chars().any(char::is_control)
        {
            return Err(McpServerValueFailure::InvalidDisplayName);
        }
        Ok(Self {
            id,
            display_name,
            endpoint,
            state: McpServerState::Disabled,
            revision: 1,
        })
    }

    /// Rehydrates validated metadata. This never restores an enabled state.
    pub fn from_persisted(
        id: McpServerId,
        display_name: impl Into<String>,
        endpoint: McpServerEndpoint,
        state: McpServerState,
        revision: u64,
    ) -> Result<Self, McpServerValueFailure> {
        if revision == 0 {
            return Err(McpServerValueFailure::InvalidRevision);
        }
        let mut server = Self::new_disabled(id, display_name, endpoint)?;
        server.state = state;
        server.revision = revision;
        Ok(server)
    }

    /// Editing is available only while Disabled; every edit advances revision.
    pub fn edited_disabled(
        &self,
        display_name: impl Into<String>,
        endpoint: McpServerEndpoint,
    ) -> Result<Self, McpServerValueFailure> {
        if self.state != McpServerState::Disabled {
            return Err(McpServerValueFailure::InvalidState);
        }
        let revision = self
            .revision
            .checked_add(1)
            .ok_or(McpServerValueFailure::InvalidRevision)?;
        Self::from_persisted(
            self.id.clone(),
            display_name,
            endpoint,
            McpServerState::Disabled,
            revision,
        )
    }

    /// Revocation is terminal; no API in this slice can re-enable a server.
    pub fn revoked(&self) -> Result<Self, McpServerValueFailure> {
        if self.state != McpServerState::Disabled {
            return Err(McpServerValueFailure::InvalidState);
        }
        let revision = self
            .revision
            .checked_add(1)
            .ok_or(McpServerValueFailure::InvalidRevision)?;
        Self::from_persisted(
            self.id.clone(),
            self.display_name.clone(),
            self.endpoint.clone(),
            McpServerState::Revoked,
            revision,
        )
    }

    pub fn id(&self) -> &McpServerId {
        &self.id
    }
    pub fn display_name(&self) -> &str {
        &self.display_name
    }
    pub fn endpoint(&self) -> &McpServerEndpoint {
        &self.endpoint
    }
    pub const fn state(&self) -> McpServerState {
        self.state
    }
    pub const fn revision(&self) -> u64 {
        self.revision
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id() -> McpServerId {
        McpServerId::new("local-mcp").unwrap()
    }

    #[test]
    fn registration_is_disabled_and_does_not_encode_any_grant() {
        let server = McpServerRegistration::new_disabled(
            id(),
            "Local MCP",
            McpServerEndpoint::parse("https://mcp.example.com/rpc").unwrap(),
        )
        .unwrap();
        assert_eq!(server.state(), McpServerState::Disabled);
        assert_eq!(server.revision(), 1);
    }

    #[test]
    fn endpoint_requires_https_except_explicit_loopback_http() {
        assert!(McpServerEndpoint::parse("https://mcp.example.com/rpc").is_ok());
        assert!(McpServerEndpoint::parse("http://localhost:3000/mcp").is_ok());
        assert!(McpServerEndpoint::parse("http://127.0.0.1:3000/mcp").is_ok());
        assert!(McpServerEndpoint::parse("http://[::1]:3000/mcp").is_ok());
        assert!(McpServerEndpoint::parse("http://mcp.example.com/rpc").is_err());
        assert!(McpServerEndpoint::parse("http://192.168.1.10:3000/mcp").is_err());
    }

    #[test]
    fn endpoint_rejects_credentials_query_fragment_and_unsupported_scheme() {
        for endpoint in [
            "https://user:pass@mcp.example.com/rpc",
            "https://mcp.example.com/rpc?access_token=secret",
            "https://mcp.example.com/rpc#fragment",
            "ftp://mcp.example.com/rpc",
            "file:///tmp/mcp",
        ] {
            assert!(
                McpServerEndpoint::parse(endpoint).is_err(),
                "accepted {endpoint}"
            );
        }
    }

    #[test]
    fn endpoint_debug_redacts_host_and_path() {
        let endpoint = McpServerEndpoint::parse("https://private.example.com/rpc/tenant").unwrap();
        let debug = format!("{endpoint:?}");
        assert_eq!(debug, "McpServerEndpoint([redacted])");
        assert!(!debug.contains("private.example.com"));
        assert!(!debug.contains("tenant"));
    }

    #[test]
    fn ids_and_display_names_are_canonical_and_bounded() {
        for invalid in ["", "UpperCase", "a b", "-prefix", "a_underscore"] {
            assert!(McpServerId::new(invalid).is_err());
        }
        for invalid in ["", " leading", "trailing ", "control\nname"] {
            assert!(
                McpServerRegistration::new_disabled(
                    id(),
                    invalid,
                    McpServerEndpoint::parse("https://mcp.example.com").unwrap()
                )
                .is_err()
            );
        }
    }

    #[test]
    fn revoked_registration_is_terminal_and_edits_advance_revision() {
        let original = McpServerRegistration::new_disabled(
            id(),
            "Local MCP",
            McpServerEndpoint::parse("https://mcp.example.com/rpc").unwrap(),
        )
        .unwrap();
        let edited = original
            .edited_disabled(
                "Local MCP v2",
                McpServerEndpoint::parse("https://mcp.example.com/v2").unwrap(),
            )
            .unwrap();
        assert_eq!(edited.revision(), 2);
        assert_eq!(edited.state(), McpServerState::Disabled);
        let revoked = edited.revoked().unwrap();
        assert_eq!(revoked.state(), McpServerState::Revoked);
        assert_eq!(revoked.revision(), 3);
        assert_eq!(
            revoked.edited_disabled(
                "Resurrected",
                McpServerEndpoint::parse("https://mcp.example.com").unwrap()
            ),
            Err(McpServerValueFailure::InvalidState)
        );
    }
}
