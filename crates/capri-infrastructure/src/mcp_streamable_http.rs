//! Cliente Streamable HTTP MCP com DNS validado e pinning de endereço.
//!
//! Este módulo apenas prepara um transporte cliente. Não executa tools, não
//! persiste aprovações e não concede permissões. A conexão/descoberta deve ser
//! iniciada por um fluxo explícito de aplicação, fora da thread de renderização.

use std::net::{IpAddr, SocketAddr, ToSocketAddrs};
use std::time::Duration;

use capri_domain::mcp::{
    McpServerEndpoint, McpServerRegistration, McpServerState, McpServerValueFailure,
};
use rmcp::transport::streamable_http_client::{
    StreamableHttpClientTransport, StreamableHttpClientTransportConfig,
};
use url::{Host, Url};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const READ_TIMEOUT: Duration = Duration::from_secs(5);
const TOTAL_TIMEOUT: Duration = Duration::from_secs(30);
const CONTROL_TIMEOUT: Duration = Duration::from_secs(5);
const SESSION_RECOVERY_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_JSON_RESPONSE_BYTES: usize = 1024 * 1024;
const MAX_SSE_EVENT_BYTES: usize = 64 * 1024;
const MAX_ERROR_RESPONSE_BYTES: usize = 8 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpStreamableHttpFailure {
    ServerDisabled,
    ServerRevoked,
    InvalidEndpoint,
    DnsResolutionFailed,
    DnsReturnedNoAddresses,
    UnsafeResolvedAddress,
    HttpClientBuildFailed,
    RuntimeUnavailable,
}

/// Resolve, validate and pin a configured server endpoint, then prepare an
/// RMCP Streamable HTTP client transport.
///
/// DNS is performed on Tokio's blocking pool because the platform resolver is
/// synchronous. The caller must invoke this from Capri's managed backend Tokio
/// runtime; this function does not create or own a runtime. Constructing the
/// transport does not open a socket or send an MCP request.
pub async fn prepare_streamable_http_transport(
    server: McpServerRegistration,
) -> Result<StreamableHttpClientTransport<reqwest::Client>, McpStreamableHttpFailure> {
    match server.state() {
        McpServerState::Disabled => return Err(McpStreamableHttpFailure::ServerDisabled),
        McpServerState::Revoked => return Err(McpStreamableHttpFailure::ServerRevoked),
    }

    tokio::task::spawn_blocking(move || prepare_transport_blocking(server))
        .await
        .map_err(|_| McpStreamableHttpFailure::RuntimeUnavailable)?
}

fn prepare_transport_blocking(
    server: McpServerRegistration,
) -> Result<StreamableHttpClientTransport<reqwest::Client>, McpStreamableHttpFailure> {
    match server.state() {
        McpServerState::Disabled => return Err(McpStreamableHttpFailure::ServerDisabled),
        McpServerState::Revoked => return Err(McpStreamableHttpFailure::ServerRevoked),
    }

    let endpoint = server.endpoint().clone();
    let (host_to_pin, resolved_addresses) = resolve_and_validate_endpoint(&endpoint)?;
    let client = build_pinned_http_client(&endpoint, host_to_pin.as_deref(), &resolved_addresses)?;

    // RMCP's default config is stateless-friendly. No auth header is set.
    // Session recovery is disabled to prevent transparent request replay.
    let config = StreamableHttpClientTransportConfig::with_uri(endpoint.as_str().to_owned())
        .max_concurrent_requests(1)
        .control_request_timeout(CONTROL_TIMEOUT)
        .session_recovery_timeout(SESSION_RECOVERY_TIMEOUT)
        .max_json_response_size(MAX_JSON_RESPONSE_BYTES)
        .max_sse_event_size(MAX_SSE_EVENT_BYTES)
        .max_error_response_size(MAX_ERROR_RESPONSE_BYTES)
        .reinit_on_expired_session(false);

    Ok(StreamableHttpClientTransport::with_client(client, config))
}

fn resolve_and_validate_endpoint(
    endpoint: &McpServerEndpoint,
) -> Result<(Option<String>, Vec<SocketAddr>), McpStreamableHttpFailure> {
    let parsed =
        Url::parse(endpoint.as_str()).map_err(|_| McpStreamableHttpFailure::InvalidEndpoint)?;
    let port = parsed
        .port_or_known_default()
        .ok_or(McpStreamableHttpFailure::InvalidEndpoint)?;

    let (host_to_pin, addresses) = match parsed
        .host()
        .ok_or(McpStreamableHttpFailure::InvalidEndpoint)?
    {
        Host::Domain(domain) => {
            let mut addresses = (domain, port)
                .to_socket_addrs()
                .map_err(|_| McpStreamableHttpFailure::DnsResolutionFailed)?
                .collect::<Vec<_>>();
            addresses.sort_unstable();
            addresses.dedup();
            (Some(domain.to_owned()), addresses)
        }
        Host::Ipv4(address) => (None, vec![SocketAddr::new(IpAddr::V4(address), port)]),
        Host::Ipv6(address) => (None, vec![SocketAddr::new(IpAddr::V6(address), port)]),
    };

    validate_resolved_addresses(endpoint, &addresses)?;
    Ok((host_to_pin, addresses))
}

fn validate_resolved_addresses(
    endpoint: &McpServerEndpoint,
    addresses: &[SocketAddr],
) -> Result<(), McpStreamableHttpFailure> {
    if addresses.is_empty() {
        return Err(McpStreamableHttpFailure::DnsReturnedNoAddresses);
    }

    let ips = addresses.iter().map(SocketAddr::ip).collect::<Vec<_>>();
    endpoint
        .validate_resolved_addresses(&ips)
        .map_err(|failure| match failure {
            McpServerValueFailure::NoResolvedAddresses => {
                McpStreamableHttpFailure::DnsReturnedNoAddresses
            }
            McpServerValueFailure::UnsafeResolvedAddress => {
                McpStreamableHttpFailure::UnsafeResolvedAddress
            }
            _ => McpStreamableHttpFailure::InvalidEndpoint,
        })
}

fn build_pinned_http_client(
    endpoint: &McpServerEndpoint,
    host_to_pin: Option<&str>,
    addresses: &[SocketAddr],
) -> Result<reqwest::Client, McpStreamableHttpFailure> {
    validate_resolved_addresses(endpoint, addresses)?;

    let mut builder = reqwest::Client::builder()
        .tls_backend_rustls()
        .tls_danger_accept_invalid_certs(false)
        .tls_danger_accept_invalid_hostnames(false)
        .tls_sni(true)
        .redirect(reqwest::redirect::Policy::none())
        .retry(reqwest::retry::never())
        .no_proxy()
        .referer(false)
        .connect_timeout(CONNECT_TIMEOUT)
        .read_timeout(READ_TIMEOUT)
        .timeout(TOTAL_TIMEOUT)
        .pool_max_idle_per_host(1)
        .http1_max_headers(64);

    if let Some(host) = host_to_pin {
        builder = builder.resolve_to_addrs(host, addresses);
    }

    builder
        .build()
        .map_err(|_| McpStreamableHttpFailure::HttpClientBuildFailed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn endpoint(value: &str) -> McpServerEndpoint {
        McpServerEndpoint::parse(value).unwrap()
    }

    #[test]
    fn pinned_client_accepts_only_fully_validated_public_dns_answers() {
        let endpoint = endpoint("https://mcp.example.com/rpc");
        let valid = [
            "1.1.1.1:443".parse::<SocketAddr>().unwrap(),
            "[2606:4700:4700::1111]:443".parse::<SocketAddr>().unwrap(),
        ];
        let client = build_pinned_http_client(&endpoint, Some("mcp.example.com"), &valid);
        assert!(client.is_ok());

        let mixed = [valid[0], "10.0.0.1:443".parse::<SocketAddr>().unwrap()];
        assert_eq!(
            build_pinned_http_client(&endpoint, Some("mcp.example.com"), &mixed).err(),
            Some(McpStreamableHttpFailure::UnsafeResolvedAddress)
        );
    }

    #[test]
    fn loopback_http_is_limited_to_loopback_resolution() {
        let endpoint = endpoint("http://127.0.0.1:3000/mcp");
        let loopback = ["127.0.0.1:3000".parse::<SocketAddr>().unwrap()];
        assert!(build_pinned_http_client(&endpoint, None, &loopback).is_ok());

        let private = ["192.168.1.20:3000".parse::<SocketAddr>().unwrap()];
        assert_eq!(
            build_pinned_http_client(&endpoint, None, &private).err(),
            Some(McpStreamableHttpFailure::UnsafeResolvedAddress)
        );
    }

    #[test]
    fn disabled_server_is_rejected_before_transport_preparation() {
        let server = McpServerRegistration::new_disabled(
            capri_domain::mcp::McpServerId::new("remote").unwrap(),
            "Remote MCP",
            endpoint("https://mcp.example.com/rpc"),
        )
        .unwrap();

        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let result = runtime.block_on(prepare_streamable_http_transport(server));
        assert!(matches!(
            result,
            Err(McpStreamableHttpFailure::ServerDisabled)
        ));
    }

    #[test]
    fn revoked_server_is_rejected_before_transport_preparation() {
        let server = McpServerRegistration::new_disabled(
            capri_domain::mcp::McpServerId::new("remote").unwrap(),
            "Remote MCP",
            endpoint("https://mcp.example.com/rpc"),
        )
        .unwrap()
        .revoked()
        .unwrap();

        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let result = runtime.block_on(prepare_streamable_http_transport(server));
        assert!(matches!(
            result,
            Err(McpStreamableHttpFailure::ServerRevoked)
        ));
    }
}
