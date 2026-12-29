//! Transporte Streamable HTTP MCP com DNS validado e pinning de endereço.
//!
//! Os casos de uso expõem somente probes limitados e inventário de tools em
//! estado Pending. Eles fecham a sessão e não criam manifestos, permissões,
//! registros no dispatcher ou capacidades de execução remota.

use std::net::{IpAddr, SocketAddr, ToSocketAddrs};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use tokio::sync::Semaphore;

use capri_application::mcp_catalog::{
    MAX_DISCOVERED_RESOURCES_PER_SERVER, MAX_DISCOVERED_TOOLS_PER_SERVER,
    MAX_MCP_INPUT_SCHEMA_BYTES, McpDiscoveredToolSummary, McpToolCatalogService,
};
use capri_application::mcp_discovery::{
    McpDiscoveryFailure, McpDiscoveryPort, McpDiscoverySummary,
};
use capri_application::mcp_servers::{
    McpServerConnectionPermit, McpServerRegistryFailure, McpServerRegistryService,
};
use capri_domain::mcp::{McpServerEndpoint, McpServerValueFailure};
use capri_domain::mcp_catalog::{McpDiscoveredResource, McpDiscoveredTool};
use rmcp::transport::streamable_http_client::{
    StreamableHttpClientTransport, StreamableHttpClientTransportConfig,
};
use rmcp::{
    ClientLifecycleMode, ClientServiceExt,
    model::{ClientConfig, ProtocolVersion},
};
use url::{Host, Url};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const READ_IDLE_TIMEOUT: Duration = Duration::from_secs(60);
const DNS_RESOLUTION_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_DNS_ANSWERS: usize = 32;
const MAX_CONCURRENT_DNS_RESOLUTIONS: usize = 1;
const RUNTIME_SHUTDOWN_TIMEOUT: Duration = Duration::from_millis(250);
const CONTROL_TIMEOUT: Duration = Duration::from_secs(5);
const SESSION_RECOVERY_TIMEOUT: Duration = Duration::from_secs(5);
const PROBE_HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);
const PROBE_CLOSE_TIMEOUT: Duration = Duration::from_secs(2);
const TOOL_LIST_TIMEOUT: Duration = Duration::from_secs(15);
const MAX_TOOL_LIST_PAGES: usize = 4;
const MAX_JSON_RESPONSE_BYTES: usize = 1024 * 1024;
const MAX_SSE_EVENT_BYTES: usize = 64 * 1024;
const MAX_ERROR_RESPONSE_BYTES: usize = 8 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpStreamableHttpFailure {
    ServerNotFound,
    ServerRevoked,
    ServerRevisionMismatch,
    ConnectionPermitExpired,
    RegistryUnavailable,
    InvalidEndpoint,
    DnsResolutionFailed,
    DnsResolutionTimeout,
    DnsReturnedNoAddresses,
    TooManyDnsAnswers,
    UnsafeResolvedAddress,
    HttpClientBuildFailed,
    HandshakeTimeout,
    HandshakeFailed,
    ToolListingTimeout,
    ToolListingFailed,
    TooManyDiscoveredTools,
    InvalidRemoteToolSchema,
    ResourceListingTimeout,
    ResourceListingFailed,
    TooManyDiscoveredResources,
    InvalidRemoteResourceMetadata,
    CatalogUpdateFailed,
    ServerChangedDuringProbe,
    SessionCloseTimeout,
    SessionCloseFailed,
    RuntimeUnavailable,
}

/// Performs one explicit MCP discovery probe and closes the connection.
///
/// The permit is checked before DNS and consumed again immediately before the
/// RMCP handshake. The raw transport and running client never escape this
/// function, preventing callers from retaining a prepared connection after
/// revocation. This probe only performs `server/discover`; it never lists or
/// calls tools/resources.
pub async fn probe_streamable_http_server(
    registry: McpServerRegistryService,
    permit: McpServerConnectionPermit,
) -> Result<(), McpStreamableHttpFailure> {
    let server = registry
        .validate_connection_probe(&permit)
        .map_err(map_registry_failure)?;

    let endpoint = server.endpoint().clone();
    let (host_to_pin, resolved_addresses) =
        resolve_endpoint_with_deadline(endpoint.clone(), DNS_RESOLUTION_TIMEOUT).await?;

    let transport =
        build_streamable_http_transport(&endpoint, host_to_pin.as_deref(), &resolved_addresses)?;

    // DNS may block and the user may edit/revoke the server meanwhile. Consume
    // the single-use permit only at the final connection boundary.
    registry
        .consume_connection_probe(permit)
        .map_err(map_registry_failure)?;

    let mut client = tokio::time::timeout(
        PROBE_HANDSHAKE_TIMEOUT,
        ClientConfig::default().serve_with_lifecycle(
            transport,
            ClientLifecycleMode::Discover {
                preferred_versions: vec![ProtocolVersion::V_2026_07_28],
            },
        ),
    )
    .await
    .map_err(|_| McpStreamableHttpFailure::HandshakeTimeout)?
    .map_err(|_| McpStreamableHttpFailure::HandshakeFailed)?;

    // A revocation during the bounded handshake is observed before success is
    // reported. The client is closed either way; no reusable session is exposed.
    let current = match registry.get_server(server.id()) {
        Ok(current) => current,
        Err(failure) => {
            let _ = client.close_with_timeout(PROBE_CLOSE_TIMEOUT).await;
            return Err(map_registry_failure(failure));
        }
    };
    let remains_current = current.as_ref().is_some_and(|current| {
        current.state() == capri_domain::mcp::McpServerState::Disabled
            && current.revision() == server.revision()
    });
    if !remains_current {
        let _ = client.close_with_timeout(PROBE_CLOSE_TIMEOUT).await;
        return Err(match current {
            Some(current) if current.state() == capri_domain::mcp::McpServerState::Revoked => {
                McpStreamableHttpFailure::ServerRevoked
            }
            Some(current) if current.revision() != server.revision() => {
                McpStreamableHttpFailure::ServerRevisionMismatch
            }
            _ => McpStreamableHttpFailure::ServerRevoked,
        });
    }

    match client.close_with_timeout(PROBE_CLOSE_TIMEOUT).await {
        Ok(Some(_)) => Ok(()),
        Ok(None) => Err(McpStreamableHttpFailure::SessionCloseTimeout),
        Err(_) => Err(McpStreamableHttpFailure::SessionCloseFailed),
    }
}

/// Connects only after explicit user authorization, retrieves a bounded tool
/// inventory, stores every remote entry as Pending, and closes the session.
///
/// This does not create ToolManifest values, grants, dispatcher registrations,
/// or execution capabilities. Human review and local policy remain separate.
pub async fn discover_streamable_http_tools(
    registry: McpServerRegistryService,
    catalog: McpToolCatalogService,
    permit: McpServerConnectionPermit,
) -> Result<Vec<McpDiscoveredToolSummary>, McpStreamableHttpFailure> {
    let server = registry
        .validate_connection_probe(&permit)
        .map_err(map_registry_failure)?;

    let endpoint = server.endpoint().clone();
    let (host_to_pin, resolved_addresses) =
        resolve_endpoint_with_deadline(endpoint.clone(), DNS_RESOLUTION_TIMEOUT).await?;

    let transport =
        build_streamable_http_transport(&endpoint, host_to_pin.as_deref(), &resolved_addresses)?;

    // Consume the single-use permit immediately before the handshake opens the
    // network connection, not while DNS resolution or client construction runs.
    registry
        .consume_connection_probe(permit)
        .map_err(map_registry_failure)?;

    let mut client = tokio::time::timeout(
        PROBE_HANDSHAKE_TIMEOUT,
        ClientConfig::default().serve_with_lifecycle(
            transport,
            ClientLifecycleMode::Discover {
                preferred_versions: vec![ProtocolVersion::V_2026_07_28],
            },
        ),
    )
    .await
    .map_err(|_| McpStreamableHttpFailure::HandshakeTimeout)?
    .map_err(|_| McpStreamableHttpFailure::HandshakeFailed)?;

    // Do not send tools/list if the server was edited or revoked during
    // connection setup.
    let current = match registry.get_server(server.id()) {
        Ok(current) => current,
        Err(failure) => {
            let _ = client.close_with_timeout(PROBE_CLOSE_TIMEOUT).await;
            return Err(map_registry_failure(failure));
        }
    };
    if !current.as_ref().is_some_and(|current| {
        current.state() == capri_domain::mcp::McpServerState::Disabled
            && current.revision() == server.revision()
    }) {
        let _ = client.close_with_timeout(PROBE_CLOSE_TIMEOUT).await;
        return Err(match current {
            Some(current) if current.state() == capri_domain::mcp::McpServerState::Revoked => {
                McpStreamableHttpFailure::ServerRevoked
            }
            Some(current) if current.revision() != server.revision() => {
                McpStreamableHttpFailure::ServerRevisionMismatch
            }
            _ => McpStreamableHttpFailure::ServerRevoked,
        });
    }

    // Query each optional MCP catalog only when its capability was negotiated.
    // Resources-only servers must not be required to implement tools/list.
    let supports_tools = client
        .peer()
        .peer_info()
        .is_some_and(|info| info.capabilities.tools.is_some());
    let tools = if supports_tools {
        let listing = tokio::time::timeout(
            TOOL_LIST_TIMEOUT,
            client
                .peer()
                .list_all_tools_with_max_pages(MAX_TOOL_LIST_PAGES),
        )
        .await;
        match listing {
            Err(_) => {
                let _ = client.close_with_timeout(PROBE_CLOSE_TIMEOUT).await;
                return Err(McpStreamableHttpFailure::ToolListingTimeout);
            }
            Ok(Err(_)) => {
                let _ = client.close_with_timeout(PROBE_CLOSE_TIMEOUT).await;
                return Err(McpStreamableHttpFailure::ToolListingFailed);
            }
            Ok(Ok(listing)) => listing.items,
        }
    } else {
        Vec::new()
    };

    // Resource discovery stores metadata only. Do not send resources/list when
    // the server did not advertise the resources capability during handshake.
    // No resources/read request is sent in this workflow.
    let supports_resources = client
        .peer()
        .peer_info()
        .is_some_and(|info| info.capabilities.resources.is_some());
    let resources = if supports_resources {
        let resource_listing = tokio::time::timeout(
            TOOL_LIST_TIMEOUT,
            client
                .peer()
                .list_all_resources_with_max_pages(MAX_TOOL_LIST_PAGES),
        )
        .await;
        match resource_listing {
            Err(_) => {
                let _ = client.close_with_timeout(PROBE_CLOSE_TIMEOUT).await;
                return Err(McpStreamableHttpFailure::ResourceListingTimeout);
            }
            Ok(Err(_)) => {
                let _ = client.close_with_timeout(PROBE_CLOSE_TIMEOUT).await;
                return Err(McpStreamableHttpFailure::ResourceListingFailed);
            }
            Ok(Ok(listing)) => listing.items,
        }
    } else {
        Vec::new()
    };
    if resources.len() > MAX_DISCOVERED_RESOURCES_PER_SERVER {
        let _ = client.close_with_timeout(PROBE_CLOSE_TIMEOUT).await;
        return Err(McpStreamableHttpFailure::TooManyDiscoveredResources);
    }

    let mut resource_entries = Vec::with_capacity(resources.len());
    for resource in resources {
        let entry = match McpDiscoveredResource::new_pending(
            server.id().clone(),
            server.revision(),
            resource.uri,
            resource.name,
            resource.title,
            resource.description,
            resource.mime_type,
            resource.size,
        ) {
            Ok(entry) => entry,
            Err(_) => {
                let _ = client.close_with_timeout(PROBE_CLOSE_TIMEOUT).await;
                return Err(McpStreamableHttpFailure::InvalidRemoteResourceMetadata);
            }
        };
        resource_entries.push(entry);
    }

    if tools.len() > MAX_DISCOVERED_TOOLS_PER_SERVER {
        let _ = client.close_with_timeout(PROBE_CLOSE_TIMEOUT).await;
        return Err(McpStreamableHttpFailure::TooManyDiscoveredTools);
    }

    let mut entries = Vec::with_capacity(tools.len());
    for tool in tools {
        let schema = match serde_json::to_string(tool.input_schema.as_ref()) {
            Ok(schema) if schema.len() <= MAX_MCP_INPUT_SCHEMA_BYTES => schema,
            _ => {
                let _ = client.close_with_timeout(PROBE_CLOSE_TIMEOUT).await;
                return Err(McpStreamableHttpFailure::InvalidRemoteToolSchema);
            }
        };

        let entry = match McpDiscoveredTool::new_pending(
            server.id().clone(),
            server.revision(),
            tool.name.into_owned(),
            tool.description.map(|description| description.into_owned()),
            schema,
        ) {
            Ok(entry) => entry,
            Err(_) => {
                let _ = client.close_with_timeout(PROBE_CLOSE_TIMEOUT).await;
                return Err(McpStreamableHttpFailure::InvalidRemoteToolSchema);
            }
        };
        entries.push(entry);
    }

    // The application catalog rechecks the current server revision before
    // writing. A refresh preserves review only for byte-identical content;
    // every changed entry returns to Pending.
    if catalog
        .replace_discovery_snapshot(server.id(), server.revision(), entries)
        .is_err()
    {
        let _ = client.close_with_timeout(PROBE_CLOSE_TIMEOUT).await;
        return Err(McpStreamableHttpFailure::CatalogUpdateFailed);
    }

    if catalog
        .replace_resource_discovery_snapshot(server.id(), server.revision(), resource_entries)
        .is_err()
    {
        let _ = client.close_with_timeout(PROBE_CLOSE_TIMEOUT).await;
        return Err(McpStreamableHttpFailure::CatalogUpdateFailed);
    }

    let current = match registry.get_server(server.id()) {
        Ok(current) => current,
        Err(failure) => {
            let _ = client.close_with_timeout(PROBE_CLOSE_TIMEOUT).await;
            return Err(map_registry_failure(failure));
        }
    };
    if !current.as_ref().is_some_and(|current| {
        current.state() == capri_domain::mcp::McpServerState::Disabled
            && current.revision() == server.revision()
    }) {
        let _ = client.close_with_timeout(PROBE_CLOSE_TIMEOUT).await;
        return Err(match current {
            Some(current) if current.state() == capri_domain::mcp::McpServerState::Revoked => {
                McpStreamableHttpFailure::ServerRevoked
            }
            Some(current) if current.revision() != server.revision() => {
                McpStreamableHttpFailure::ServerRevisionMismatch
            }
            _ => McpStreamableHttpFailure::ServerRevoked,
        });
    }

    let summaries = match catalog.list_tool_summaries_by_server_id(server.id().as_str()) {
        Ok(summaries) => summaries,
        Err(_) => {
            let _ = client.close_with_timeout(PROBE_CLOSE_TIMEOUT).await;
            return Err(McpStreamableHttpFailure::CatalogUpdateFailed);
        }
    };

    match client.close_with_timeout(PROBE_CLOSE_TIMEOUT).await {
        Ok(Some(_)) => Ok(summaries),
        Ok(None) => Err(McpStreamableHttpFailure::SessionCloseTimeout),
        Err(_) => Err(McpStreamableHttpFailure::SessionCloseFailed),
    }
}

type EndpointResolution = Result<(Option<String>, Vec<SocketAddr>), McpStreamableHttpFailure>;

fn dns_resolution_gate() -> Arc<Semaphore> {
    static GATE: OnceLock<Arc<Semaphore>> = OnceLock::new();
    GATE.get_or_init(|| Arc::new(Semaphore::new(MAX_CONCURRENT_DNS_RESOLUTIONS)))
        .clone()
}

async fn resolve_endpoint_with_deadline(
    endpoint: McpServerEndpoint,
    timeout: Duration,
) -> EndpointResolution {
    await_bounded_blocking_resolution(dns_resolution_gate(), timeout, move || {
        resolve_and_validate_endpoint(&endpoint)
    })
    .await
}

async fn await_bounded_blocking_resolution<F>(
    gate: Arc<Semaphore>,
    timeout: Duration,
    resolve: F,
) -> EndpointResolution
where
    F: FnOnce() -> EndpointResolution + Send + 'static,
{
    let deadline = tokio::time::Instant::now() + timeout;
    let permit = match tokio::time::timeout_at(deadline, gate.acquire_owned()).await {
        Ok(Ok(permit)) => permit,
        Ok(Err(_)) => return Err(McpStreamableHttpFailure::RuntimeUnavailable),
        Err(_) => return Err(McpStreamableHttpFailure::DnsResolutionTimeout),
    };

    let task = tokio::task::spawn_blocking(move || {
        // A timed-out resolver cannot be forcibly cancelled. Keep the slot
        // occupied until it exits so repeated requests cannot accumulate
        // detached blocking resolver workers.
        let _permit = permit;
        resolve()
    });

    match tokio::time::timeout_at(deadline, task).await {
        Err(_) => Err(McpStreamableHttpFailure::DnsResolutionTimeout),
        Ok(Err(_)) => Err(McpStreamableHttpFailure::RuntimeUnavailable),
        Ok(Ok(result)) => result,
    }
}

fn map_registry_failure(failure: McpServerRegistryFailure) -> McpStreamableHttpFailure {
    match failure {
        McpServerRegistryFailure::NotFound => McpStreamableHttpFailure::ServerNotFound,
        McpServerRegistryFailure::InvalidState => McpStreamableHttpFailure::ServerRevoked,
        McpServerRegistryFailure::RevisionMismatch | McpServerRegistryFailure::Conflict => {
            McpStreamableHttpFailure::ServerRevisionMismatch
        }
        McpServerRegistryFailure::ConnectionPermitExpired => {
            McpStreamableHttpFailure::ConnectionPermitExpired
        }
        McpServerRegistryFailure::StoreUnavailable
        | McpServerRegistryFailure::CorruptData
        | McpServerRegistryFailure::InvalidRegistration(_) => {
            McpStreamableHttpFailure::RegistryUnavailable
        }
    }
}

fn build_streamable_http_transport(
    endpoint: &McpServerEndpoint,
    host_to_pin: Option<&str>,
    addresses: &[SocketAddr],
) -> Result<StreamableHttpClientTransport<reqwest::Client>, McpStreamableHttpFailure> {
    let client = build_pinned_http_client(endpoint, host_to_pin, addresses)?;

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
            let resolved = (domain, port)
                .to_socket_addrs()
                .map_err(|_| McpStreamableHttpFailure::DnsResolutionFailed)?;
            let addresses = collect_bounded_unique_addresses(resolved)?;
            (Some(domain.to_owned()), addresses)
        }
        Host::Ipv4(address) => (None, vec![SocketAddr::new(IpAddr::V4(address), port)]),
        Host::Ipv6(address) => (None, vec![SocketAddr::new(IpAddr::V6(address), port)]),
    };

    validate_resolved_addresses(endpoint, &addresses)?;
    Ok((host_to_pin, addresses))
}

fn collect_bounded_unique_addresses<I>(
    resolved: I,
) -> Result<Vec<SocketAddr>, McpStreamableHttpFailure>
where
    I: IntoIterator<Item = SocketAddr>,
{
    let mut addresses = Vec::with_capacity(MAX_DNS_ANSWERS);
    for address in resolved {
        if !addresses.contains(&address) {
            addresses.push(address);
            if addresses.len() > MAX_DNS_ANSWERS {
                return Err(McpStreamableHttpFailure::TooManyDnsAnswers);
            }
        }
    }

    if addresses.is_empty() {
        return Err(McpStreamableHttpFailure::DnsReturnedNoAddresses);
    }

    addresses.sort_unstable();
    Ok(addresses)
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
    build_pinned_http_client_with_timeouts(
        endpoint,
        host_to_pin,
        addresses,
        CONNECT_TIMEOUT,
        READ_IDLE_TIMEOUT,
    )
}

fn build_pinned_http_client_with_timeouts(
    endpoint: &McpServerEndpoint,
    host_to_pin: Option<&str>,
    addresses: &[SocketAddr],
    connect_timeout: Duration,
    read_idle_timeout: Duration,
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
        .connect_timeout(connect_timeout)
        .read_timeout(read_idle_timeout)
        .pool_max_idle_per_host(1)
        .http1_max_headers(64);

    if let Some(host) = host_to_pin {
        builder = builder.resolve_to_addrs(host, addresses);
    }

    builder
        .build()
        .map_err(|_| McpStreamableHttpFailure::HttpClientBuildFailed)
}

/// Owns one managed Tokio runtime for MCP discovery operations.
///
/// The desktop invokes the Application use case from a GPUI background task.
/// Network I/O therefore never runs on the render thread, and the runtime is
/// created once during composition rather than once per discovery call.
pub struct TokioMcpStreamableHttpDiscoveryAdapter {
    runtime: Option<tokio::runtime::Runtime>,
}

impl std::fmt::Debug for TokioMcpStreamableHttpDiscoveryAdapter {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("TokioMcpStreamableHttpDiscoveryAdapter([managed-runtime])")
    }
}

impl TokioMcpStreamableHttpDiscoveryAdapter {
    pub fn new() -> std::io::Result<Self> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("capri-mcp-discovery")
            .enable_all()
            .build()?;
        Ok(Self {
            runtime: Some(runtime),
        })
    }
}

impl Drop for TokioMcpStreamableHttpDiscoveryAdapter {
    fn drop(&mut self) {
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_timeout(RUNTIME_SHUTDOWN_TIMEOUT);
        }
    }
}

impl McpDiscoveryPort for TokioMcpStreamableHttpDiscoveryAdapter {
    fn discover(
        &self,
        registry: McpServerRegistryService,
        catalog: McpToolCatalogService,
        server_id: capri_domain::mcp::McpServerId,
        permit: McpServerConnectionPermit,
    ) -> Result<McpDiscoverySummary, McpDiscoveryFailure> {
        let runtime = self
            .runtime
            .as_ref()
            .ok_or(McpDiscoveryFailure::AdapterUnavailable)?;
        let tools = runtime
            .block_on(discover_streamable_http_tools(
                registry,
                catalog.clone(),
                permit,
            ))
            .map_err(|_| McpDiscoveryFailure::DiscoveryFailed)?;
        let resources = catalog
            .list_resource_summaries_by_server_id(server_id.as_str())
            .map_err(|_| McpDiscoveryFailure::CatalogUnavailable)?;
        Ok(McpDiscoverySummary {
            tools_discovered: tools.len(),
            resources_discovered: resources.len(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;
    use capri_domain::mcp_catalog::McpDiscoveredResource;

    fn endpoint(value: &str) -> McpServerEndpoint {
        McpServerEndpoint::parse(value).unwrap()
    }


    #[test]
    fn dns_answer_collection_deduplicates_sorts_and_accepts_the_limit() {
        let first = "1.1.1.2:443".parse::<SocketAddr>().unwrap();
        let second = "1.1.1.1:443".parse::<SocketAddr>().unwrap();
        let mut answers = vec![first, second, first];
        for index in 3..=MAX_DNS_ANSWERS {
            answers.push(
                SocketAddr::new(
                    IpAddr::V4(Ipv4Addr::new(1, 1, 1, index as u8)),
                    443,
                )
            );
        }

        let collected = collect_bounded_unique_addresses(answers).unwrap();
        assert_eq!(collected.len(), MAX_DNS_ANSWERS);
        assert!(collected.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(collected[0], "1.1.1.1:443".parse::<SocketAddr>().unwrap());
    }

    #[test]
    fn dns_answer_collection_stops_at_first_unique_answer_over_the_limit() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        let observed = AtomicUsize::new(0);
        let answers = (0..100).map(|index| {
            observed.fetch_add(1, Ordering::SeqCst);
            SocketAddr::new(
                IpAddr::V4(Ipv4Addr::new(1, 1, 1, (index + 1) as u8)),
                443,
            )
        });

        assert_eq!(
            collect_bounded_unique_addresses(answers),
            Err(McpStreamableHttpFailure::TooManyDnsAnswers)
        );
        assert_eq!(observed.load(Ordering::SeqCst), MAX_DNS_ANSWERS + 1);
    }

    #[test]
    fn dns_answer_collection_rejects_empty_results() {
        assert_eq!(
            collect_bounded_unique_addresses(std::iter::empty()),
            Err(McpStreamableHttpFailure::DnsReturnedNoAddresses)
        );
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
    fn reqwest_connects_to_the_explicitly_pinned_hostname_address() {
        use std::io::{Read, Write};
        use std::net::{IpAddr, Ipv4Addr, TcpListener};
        use std::thread;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let endpoint = endpoint(&format!("http://localhost:{}/mcp", address.port()));
        let pinned = [address];
        let client = build_pinned_http_client(&endpoint, Some("localhost"), &pinned).unwrap();
        let expected_host = format!("host: localhost:{}", address.port());

        let server_thread = thread::spawn(move || {
            let (mut stream, peer) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            assert_eq!(peer.ip(), IpAddr::V4(Ipv4Addr::LOCALHOST));

            let mut request = Vec::new();
            let mut buffer = [0_u8; 1024];
            loop {
                let count = stream.read(&mut buffer).unwrap();
                assert!(
                    count > 0,
                    "HTTP client closed before sending request headers"
                );
                request.extend_from_slice(&buffer[..count]);
                if request.windows(4).any(|window| window == b"\r\n\r\n") {
                    break;
                }
            }
            let request = String::from_utf8_lossy(&request).to_ascii_lowercase();
            assert!(request.starts_with("get /mcp http/1.1"));
            assert!(
                request.lines().any(|line| line == expected_host.as_str()),
                "the HTTP Host header must retain the configured hostname"
            );

            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok")
                .unwrap();
        });

        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let status = runtime
            .block_on(async { client.get(endpoint.as_str()).send().await.unwrap().status() });
        server_thread.join().unwrap();
        assert_eq!(status, reqwest::StatusCode::OK);
    }

    #[test]
    fn transport_preparation_does_not_open_a_socket() {
        use std::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let address = listener.local_addr().unwrap();
        let endpoint = endpoint(&format!("http://127.0.0.1:{}/mcp", address.port()));
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();

        runtime.block_on(async {
            let _transport = build_streamable_http_transport(&endpoint, None, &[address]).unwrap();
        });

        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock,
            "preparing a transport must not initiate a TCP connection"
        );
    }

    #[test]
    fn dns_resolution_waiter_times_out_without_spawning_another_blocking_worker() {
        use std::sync::atomic::{AtomicBool, Ordering};

        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            let gate = Arc::new(Semaphore::new(1));
            let held = gate.clone().acquire_owned().await.unwrap();
            let started = Arc::new(AtomicBool::new(false));
            let started_in_task = started.clone();

            let result = await_bounded_blocking_resolution(
                gate.clone(),
                Duration::from_millis(10),
                move || {
                    started_in_task.store(true, Ordering::SeqCst);
                    Ok((None, Vec::new()))
                },
            )
            .await;

            assert_eq!(result, Err(McpStreamableHttpFailure::DnsResolutionTimeout));
            assert!(!started.load(Ordering::SeqCst));
            drop(held);

            let result = await_bounded_blocking_resolution(gate, Duration::from_secs(1), || {
                Ok((None, Vec::new()))
            })
            .await;
            assert_eq!(result, Ok((None, Vec::new())));
        });
    }

    #[test]
    fn timed_out_dns_worker_keeps_global_slot_until_resolver_returns() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::thread;
        use std::time::Instant;

        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            let gate = Arc::new(Semaphore::new(1));
            let started = Arc::new(AtomicBool::new(false));
            let started_in_task = started.clone();

            let first = await_bounded_blocking_resolution(
                gate.clone(),
                Duration::from_millis(5),
                move || {
                    started_in_task.store(true, Ordering::SeqCst);
                    thread::sleep(Duration::from_millis(100));
                    Ok((None, Vec::new()))
                },
            )
            .await;
            assert_eq!(first, Err(McpStreamableHttpFailure::DnsResolutionTimeout));

            let wait_started = Instant::now();
            while !started.load(Ordering::SeqCst) && wait_started.elapsed() < Duration::from_secs(1)
            {
                thread::yield_now();
            }
            assert!(started.load(Ordering::SeqCst));

            let second_started = Arc::new(AtomicBool::new(false));
            let second_started_in_task = second_started.clone();
            let second = await_bounded_blocking_resolution(
                gate.clone(),
                Duration::from_millis(5),
                move || {
                    second_started_in_task.store(true, Ordering::SeqCst);
                    Ok((None, Vec::new()))
                },
            )
            .await;
            assert_eq!(second, Err(McpStreamableHttpFailure::DnsResolutionTimeout));
            assert!(!second_started.load(Ordering::SeqCst));
            assert_eq!(gate.available_permits(), 0);

            tokio::time::sleep(Duration::from_millis(120)).await;
            assert_eq!(gate.available_permits(), 1);
        });
    }

    #[test]
    fn managed_runtime_drop_does_not_wait_indefinitely_for_blocking_work() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::thread;
        use std::time::Instant;

        let adapter = TokioMcpStreamableHttpDiscoveryAdapter::new().unwrap();
        let worker_started = Arc::new(AtomicBool::new(false));
        let worker_started_in_task = worker_started.clone();
        adapter.runtime.as_ref().unwrap().block_on(async move {
            tokio::task::spawn_blocking(move || {
                worker_started_in_task.store(true, Ordering::SeqCst);
                thread::sleep(Duration::from_secs(2));
            });
        });

        let wait_started = Instant::now();
        while !worker_started.load(Ordering::SeqCst)
            && wait_started.elapsed() < Duration::from_secs(1)
        {
            thread::yield_now();
        }
        assert!(worker_started.load(Ordering::SeqCst));

        let shutdown_started = Instant::now();
        drop(adapter);
        assert!(
            shutdown_started.elapsed() < Duration::from_millis(1500),
            "managed runtime shutdown must have a finite upper bound"
        );
    }

    // Self-signed test certificate for wrong.localhost. The client targets
    // https://localhost and must reject this untrusted, mismatched certificate.
    const TEST_TLS_CERT_DER: &[u8] = &[
        0x30, 0x82, 0x01, 0xa6, 0x30, 0x82, 0x01, 0x4b, 0xa0, 0x03, 0x02, 0x01, 0x02, 0x02, 0x14,
        0x77, 0xb7, 0xdf, 0x19, 0x8b, 0x6c, 0xc8, 0x40, 0x91, 0x24, 0xcf, 0x51, 0x7e, 0x62, 0x8b,
        0xba, 0x02, 0x42, 0xf7, 0xfe, 0x30, 0x0a, 0x06, 0x08, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x04,
        0x03, 0x02, 0x30, 0x1a, 0x31, 0x18, 0x30, 0x16, 0x06, 0x03, 0x55, 0x04, 0x03, 0x0c, 0x0f,
        0x77, 0x72, 0x6f, 0x6e, 0x67, 0x2e, 0x6c, 0x6f, 0x63, 0x61, 0x6c, 0x68, 0x6f, 0x73, 0x74,
        0x30, 0x1e, 0x17, 0x0d, 0x32, 0x36, 0x31, 0x32, 0x32, 0x35, 0x30, 0x30, 0x35, 0x35, 0x35,
        0x32, 0x5a, 0x17, 0x0d, 0x33, 0x36, 0x31, 0x32, 0x32, 0x32, 0x30, 0x30, 0x35, 0x35, 0x35,
        0x32, 0x5a, 0x30, 0x1a, 0x31, 0x18, 0x30, 0x16, 0x06, 0x03, 0x55, 0x04, 0x03, 0x0c, 0x0f,
        0x77, 0x72, 0x6f, 0x6e, 0x67, 0x2e, 0x6c, 0x6f, 0x63, 0x61, 0x6c, 0x68, 0x6f, 0x73, 0x74,
        0x30, 0x59, 0x30, 0x13, 0x06, 0x07, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01, 0x06, 0x08,
        0x2a, 0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07, 0x03, 0x42, 0x00, 0x04, 0xfc, 0xbd, 0xac,
        0xfa, 0xbf, 0x53, 0xa8, 0xf5, 0xec, 0x45, 0x7e, 0x87, 0xda, 0x97, 0xa7, 0xcc, 0x25, 0x4c,
        0x2a, 0x6c, 0x3b, 0x8e, 0x2b, 0xac, 0x2f, 0x55, 0x59, 0x8c, 0x60, 0x26, 0x64, 0x23, 0x19,
        0x31, 0x59, 0x46, 0x93, 0x32, 0x1d, 0x7b, 0xde, 0x96, 0x05, 0xb8, 0xf1, 0xad, 0x43, 0xe3,
        0x38, 0x0c, 0xfa, 0xd0, 0x1e, 0xa1, 0xe6, 0xbc, 0xed, 0x2f, 0xda, 0xb7, 0xea, 0x98, 0xbf,
        0xbb, 0xa3, 0x6f, 0x30, 0x6d, 0x30, 0x1d, 0x06, 0x03, 0x55, 0x1d, 0x0e, 0x04, 0x16, 0x04,
        0x14, 0x10, 0xc0, 0x68, 0x01, 0x59, 0xc4, 0xd5, 0x83, 0x23, 0x54, 0x65, 0x42, 0xc0, 0x8e,
        0xea, 0xb0, 0xc9, 0x78, 0xd8, 0x04, 0x30, 0x1f, 0x06, 0x03, 0x55, 0x1d, 0x23, 0x04, 0x18,
        0x30, 0x16, 0x80, 0x14, 0x10, 0xc0, 0x68, 0x01, 0x59, 0xc4, 0xd5, 0x83, 0x23, 0x54, 0x65,
        0x42, 0xc0, 0x8e, 0xea, 0xb0, 0xc9, 0x78, 0xd8, 0x04, 0x30, 0x0f, 0x06, 0x03, 0x55, 0x1d,
        0x13, 0x01, 0x01, 0xff, 0x04, 0x05, 0x30, 0x03, 0x01, 0x01, 0xff, 0x30, 0x1a, 0x06, 0x03,
        0x55, 0x1d, 0x11, 0x04, 0x13, 0x30, 0x11, 0x82, 0x0f, 0x77, 0x72, 0x6f, 0x6e, 0x67, 0x2e,
        0x6c, 0x6f, 0x63, 0x61, 0x6c, 0x68, 0x6f, 0x73, 0x74, 0x30, 0x0a, 0x06, 0x08, 0x2a, 0x86,
        0x48, 0xce, 0x3d, 0x04, 0x03, 0x02, 0x03, 0x49, 0x00, 0x30, 0x46, 0x02, 0x21, 0x00, 0xd7,
        0x03, 0xb1, 0x2a, 0x86, 0x05, 0x3a, 0x6d, 0xbd, 0x4f, 0x6f, 0x60, 0xaa, 0x18, 0xde, 0x09,
        0x99, 0x2d, 0x11, 0x20, 0xea, 0x49, 0x62, 0x2a, 0x54, 0x25, 0xa0, 0x5e, 0xec, 0x51, 0xa3,
        0xfb, 0x02, 0x21, 0x00, 0xec, 0x3c, 0x5b, 0x47, 0x2b, 0xfc, 0x3a, 0x5b, 0xd2, 0x41, 0xde,
        0xda, 0xde, 0x90, 0xd9, 0x5e, 0x1b, 0xc7, 0xaf, 0x0f, 0x5c, 0xa7, 0x64, 0x1a, 0xb7, 0x1e,
        0x6b, 0x09, 0x6b, 0xdd, 0x78, 0xab,
    ];

    const TEST_TLS_KEY_DER: &[u8] = &[
        0x30, 0x77, 0x02, 0x01, 0x01, 0x04, 0x20, 0xc9, 0x6f, 0xe8, 0x92, 0x6c, 0x40, 0x9e, 0xb7,
        0x1f, 0xa4, 0xe5, 0x70, 0x30, 0x8b, 0xb5, 0xe7, 0x6b, 0xf7, 0x04, 0x9c, 0x26, 0x00, 0xdb,
        0x72, 0xb0, 0xc9, 0x8c, 0x09, 0x05, 0x1b, 0x11, 0xe0, 0xa0, 0x0a, 0x06, 0x08, 0x2a, 0x86,
        0x48, 0xce, 0x3d, 0x03, 0x01, 0x07, 0xa1, 0x44, 0x03, 0x42, 0x00, 0x04, 0xfc, 0xbd, 0xac,
        0xfa, 0xbf, 0x53, 0xa8, 0xf5, 0xec, 0x45, 0x7e, 0x87, 0xda, 0x97, 0xa7, 0xcc, 0x25, 0x4c,
        0x2a, 0x6c, 0x3b, 0x8e, 0x2b, 0xac, 0x2f, 0x55, 0x59, 0x8c, 0x60, 0x26, 0x64, 0x23, 0x19,
        0x31, 0x59, 0x46, 0x93, 0x32, 0x1d, 0x7b, 0xde, 0x96, 0x05, 0xb8, 0xf1, 0xad, 0x43, 0xe3,
        0x38, 0x0c, 0xfa, 0xd0, 0x1e, 0xa1, 0xe6, 0xbc, 0xed, 0x2f, 0xda, 0xb7, 0xea, 0x98, 0xbf,
        0xbb,
    ];

    #[test]
    fn reqwest_client_rejects_an_untrusted_and_mismatched_tls_certificate() {
        use std::io::Read;
        use std::net::TcpListener;
        use std::sync::Arc;
        use std::thread;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server_config = rustls::ServerConfig::builder_with_provider(Arc::new(
            rustls::crypto::aws_lc_rs::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(
            vec![rustls::pki_types::CertificateDer::from(
                TEST_TLS_CERT_DER.to_vec(),
            )],
            rustls::pki_types::PrivateKeyDer::Sec1(rustls::pki_types::PrivateSec1KeyDer::from(
                TEST_TLS_KEY_DER.to_vec(),
            )),
        )
        .unwrap();
        let server = thread::spawn(move || {
            let (socket, _) = listener.accept().unwrap();
            let connection = rustls::ServerConnection::new(Arc::new(server_config)).unwrap();
            let mut stream = rustls::StreamOwned::new(connection, socket);
            let mut request_byte = [0_u8; 1];
            let _ = stream.read(&mut request_byte);
        });

        let uri = format!("https://localhost:{}/mcp", address.port());
        let parsed_endpoint = endpoint(&uri);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let result = runtime.block_on(async {
            let client =
                build_pinned_http_client(&parsed_endpoint, Some("localhost"), &[address]).unwrap();
            client.get(uri).send().await
        });

        assert!(
            result.is_err(),
            "the client must reject an untrusted certificate instead of accepting the TLS peer"
        );
        server.join().unwrap();
    }

    #[test]
    fn reqwest_client_does_not_follow_http_redirects() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::thread;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut request = [0_u8; 2048];
            let _ = stream.read(&mut request).unwrap();
            let response = format!(
                "HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:{}/redirected\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                address.port()
            );
            stream.write_all(response.as_bytes()).unwrap();
        });

        let uri = format!("http://127.0.0.1:{}/mcp", address.port());
        let parsed_endpoint = endpoint(&uri);
        let addresses = [address];
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let response = runtime.block_on(async {
            let client = build_pinned_http_client(&parsed_endpoint, None, &addresses).unwrap();
            client.get(uri).send().await.unwrap()
        });

        assert_eq!(response.status(), reqwest::StatusCode::FOUND);
        server.join().unwrap();
    }

    #[test]
    fn reqwest_client_enforces_read_inactivity_timeout() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::thread;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut request = [0_u8; 2048];
            let _ = stream.read(&mut request).unwrap();
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\na")
                .unwrap();
            thread::sleep(Duration::from_secs(6));
        });

        let uri = format!("http://127.0.0.1:{}/mcp", address.port());
        let parsed_endpoint = endpoint(&uri);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let body_result = runtime.block_on(async {
            let client = build_pinned_http_client_with_timeouts(
                &parsed_endpoint,
                None,
                &[address],
                Duration::from_secs(10),
                Duration::from_secs(5),
            )
            .unwrap();
            let response = client.get(uri).send().await.unwrap();
            response.bytes().await
        });

        assert!(
            body_result.is_err(),
            "an incomplete response body must fail after the configured read-idle timeout"
        );
        server.join().unwrap();
    }

    #[test]
    fn revoked_server_probe_is_rejected_before_dns_resolution() {
        use crate::sqlite_mcp_server_registry::SqliteMcpServerRegistryStore;
        use capri_domain::mcp::McpServerId;
        use rusqlite::Connection;
        use std::sync::Arc;

        let store =
            SqliteMcpServerRegistryStore::new(Connection::open_in_memory().unwrap()).unwrap();
        let registry = McpServerRegistryService::new(Arc::new(store));
        let id = McpServerId::new("revoked-server").unwrap();
        let server = registry
            .register_disabled(
                id.clone(),
                "Revoked server",
                endpoint("https://mcp.example.com/rpc"),
            )
            .unwrap();
        let permit = registry
            .authorize_connection_probe(&id, server.revision())
            .unwrap();

        assert!(registry.revoke(&id).unwrap());

        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let failure = runtime
            .block_on(probe_streamable_http_server(registry, permit))
            .err();

        assert_eq!(failure, Some(McpStreamableHttpFailure::ServerRevoked));
    }

    #[test]
    fn explicit_probe_performs_discover_handshake_and_closes_the_connection() {
        use crate::sqlite_mcp_server_registry::SqliteMcpServerRegistryStore;
        use capri_domain::mcp::McpServerId;
        use rusqlite::Connection;
        use std::io::{Read, Write};
        use std::net::{TcpListener, TcpStream};
        use std::sync::Arc;
        use std::thread;

        fn read_http_request(stream: &mut TcpStream) -> Vec<u8> {
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut request = Vec::new();
            let mut buffer = [0_u8; 4096];
            let mut header_end = None;
            let mut content_length = 0_usize;

            loop {
                let count = stream.read(&mut buffer).unwrap();
                assert!(count > 0, "HTTP client closed before sending a request");
                request.extend_from_slice(&buffer[..count]);

                if header_end.is_none()
                    && let Some(position) =
                        request.windows(4).position(|window| window == b"\r\n\r\n")
                {
                    let headers = String::from_utf8_lossy(&request[..position]);
                    content_length = headers
                        .lines()
                        .find_map(|line| {
                            let (name, value) = line.split_once(':')?;
                            name.eq_ignore_ascii_case("content-length")
                                .then(|| value.trim().parse::<usize>().ok())
                                .flatten()
                        })
                        .expect("RMCP request should have a Content-Length");
                    header_end = Some(position + 4);
                }

                if let Some(end) = header_end
                    && request.len() >= end + content_length
                {
                    break;
                }
            }
            request
        }

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server_thread = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let request = read_http_request(&mut stream);
            let header_end = request
                .windows(4)
                .position(|window| window == b"\r\n\r\n")
                .unwrap()
                + 4;
            let request_json: serde_json::Value =
                serde_json::from_slice(&request[header_end..]).unwrap();
            assert_eq!(request_json["method"], "server/discover");

            let response_json = serde_json::json!({
                "jsonrpc": "2.0",
                "id": request_json["id"],
                "result": {
                    "resultType": "complete",
                    "supportedVersions": ["2026-07-28"],
                    "capabilities": {},
                    "ttlMs": 0,
                    "cacheScope": "private"
                }
            });
            let response_body = response_json.to_string();
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                response_body.len(),
                response_body
            );
            stream.write_all(response.as_bytes()).unwrap();
        });

        let store =
            SqliteMcpServerRegistryStore::new(Connection::open_in_memory().unwrap()).unwrap();
        let registry = McpServerRegistryService::new(Arc::new(store));
        let id = McpServerId::new("probe-http").unwrap();
        let server = registry
            .register_disabled(
                id.clone(),
                "Local probe",
                endpoint(&format!("http://127.0.0.1:{}/mcp", address.port())),
            )
            .unwrap();
        let permit = registry
            .authorize_connection_probe(&id, server.revision())
            .unwrap();

        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime
            .block_on(probe_streamable_http_server(registry.clone(), permit))
            .unwrap();
        server_thread.join().unwrap();

        let still_disabled = registry.get_server(&id).unwrap().unwrap();
        assert_eq!(
            still_disabled.state(),
            capri_domain::mcp::McpServerState::Disabled
        );
        assert_eq!(still_disabled.revision(), server.revision());
    }

    #[test]
    fn probe_reports_revocation_that_occurs_during_discovery_handshake() {
        use crate::sqlite_mcp_server_registry::SqliteMcpServerRegistryStore;
        use capri_domain::mcp::McpServerId;
        use rusqlite::Connection;
        use std::io::{Read, Write};
        use std::net::{TcpListener, TcpStream};
        use std::sync::Arc;
        use std::thread;

        fn read_http_request(stream: &mut TcpStream) -> Vec<u8> {
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut request = Vec::new();
            let mut buffer = [0_u8; 4096];
            let mut header_end = None;
            let mut content_length = 0_usize;

            loop {
                let count = stream.read(&mut buffer).unwrap();
                assert!(count > 0, "HTTP client closed before sending a request");
                request.extend_from_slice(&buffer[..count]);

                if header_end.is_none()
                    && let Some(position) =
                        request.windows(4).position(|window| window == b"\r\n\r\n")
                {
                    let headers = String::from_utf8_lossy(&request[..position]);
                    content_length = headers
                        .lines()
                        .find_map(|line| {
                            let (name, value) = line.split_once(':')?;
                            name.eq_ignore_ascii_case("content-length")
                                .then(|| value.trim().parse::<usize>().ok())
                                .flatten()
                        })
                        .expect("RMCP request should have a Content-Length");
                    header_end = Some(position + 4);
                }

                if let Some(end) = header_end
                    && request.len() >= end + content_length
                {
                    break;
                }
            }
            request
        }

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let store =
            SqliteMcpServerRegistryStore::new(Connection::open_in_memory().unwrap()).unwrap();
        let registry = McpServerRegistryService::new(Arc::new(store));
        let id = McpServerId::new("revoked-during-probe").unwrap();
        let server = registry
            .register_disabled(
                id.clone(),
                "Revocation race probe",
                endpoint(&format!("http://127.0.0.1:{}/mcp", address.port())),
            )
            .unwrap();
        let permit = registry
            .authorize_connection_probe(&id, server.revision())
            .unwrap();

        let registry_on_server = registry.clone();
        let id_on_server = id.clone();
        let server_thread = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let request = read_http_request(&mut stream);
            let header_end = request
                .windows(4)
                .position(|window| window == b"\r\n\r\n")
                .unwrap()
                + 4;
            let request_json: serde_json::Value =
                serde_json::from_slice(&request[header_end..]).unwrap();
            assert_eq!(request_json["method"], "server/discover");

            // Revoke only after the transport reached the server, but before
            // the handshake response allows the client to declare success.
            assert!(registry_on_server.revoke(&id_on_server).unwrap());

            let response_json = serde_json::json!({
                "jsonrpc": "2.0",
                "id": request_json["id"],
                "result": {
                    "resultType": "complete",
                    "supportedVersions": ["2026-07-28"],
                    "capabilities": {},
                    "ttlMs": 0,
                    "cacheScope": "private"
                }
            });
            let response_body = response_json.to_string();
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                response_body.len(),
                response_body
            );
            stream.write_all(response.as_bytes()).unwrap();
        });

        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let result = runtime.block_on(probe_streamable_http_server(registry.clone(), permit));
        server_thread.join().unwrap();

        assert_eq!(result, Err(McpStreamableHttpFailure::ServerRevoked));
        let revoked = registry.get_server(&id).unwrap().unwrap();
        assert_eq!(revoked.state(), capri_domain::mcp::McpServerState::Revoked);
        assert_eq!(revoked.revision(), server.revision() + 1);
    }

    #[derive(Default)]
    struct MemoryMcpToolCatalogStore {
        entries: std::sync::Mutex<
            std::collections::BTreeMap<capri_domain::mcp::McpServerId, Vec<McpDiscoveredTool>>,
        >,
        resources: std::sync::Mutex<
            std::collections::BTreeMap<capri_domain::mcp::McpServerId, Vec<McpDiscoveredResource>>,
        >,
        policies: std::sync::Mutex<
            std::collections::BTreeMap<
                (capri_domain::mcp::McpServerId, String),
                capri_domain::mcp_policy::McpToolExecutionPolicy,
            >,
        >,
    }

    impl capri_application::mcp_catalog::McpToolCatalogStore for MemoryMcpToolCatalogStore {
        fn list_for_server(
            &self,
            server_id: &capri_domain::mcp::McpServerId,
        ) -> Result<
            Vec<McpDiscoveredTool>,
            capri_application::mcp_catalog::McpToolCatalogStoreFailure,
        > {
            self.entries
                .lock()
                .map(|entries| entries.get(server_id).cloned().unwrap_or_default())
                .map_err(|_| {
                    capri_application::mcp_catalog::McpToolCatalogStoreFailure::Unavailable
                })
        }

        fn replace_snapshot(
            &self,
            server_id: &capri_domain::mcp::McpServerId,
            server_revision: u64,
            entries: &[McpDiscoveredTool],
        ) -> Result<(), capri_application::mcp_catalog::McpToolCatalogStoreFailure> {
            if entries.iter().any(|entry| {
                entry.server_id() != server_id
                    || entry.server_revision() != server_revision
                    || entry.review_state()
                        != capri_domain::mcp_catalog::McpToolReviewState::Pending
            }) {
                return Err(
                    capri_application::mcp_catalog::McpToolCatalogStoreFailure::CorruptData,
                );
            }
            self.entries
                .lock()
                .map(|mut stored| {
                    stored.insert(server_id.clone(), entries.to_vec());
                })
                .map_err(|_| {
                    capri_application::mcp_catalog::McpToolCatalogStoreFailure::Unavailable
                })
        }

        fn update_review(
            &self,
            entry: &McpDiscoveredTool,
            expected_revision: u64,
            expected_fingerprint: &str,
        ) -> Result<bool, capri_application::mcp_catalog::McpToolCatalogStoreFailure> {
            let mut entries = self.entries.lock().map_err(|_| {
                capri_application::mcp_catalog::McpToolCatalogStoreFailure::Unavailable
            })?;
            let Some(current) = entries.get_mut(entry.server_id()).and_then(|items| {
                items
                    .iter_mut()
                    .find(|item| item.remote_name() == entry.remote_name())
            }) else {
                return Ok(false);
            };
            if current.revision() != expected_revision
                || current.content_fingerprint() != expected_fingerprint
            {
                return Ok(false);
            }
            *current = entry.clone();
            Ok(true)
        }

        fn list_resources_for_server(
            &self,
            server_id: &capri_domain::mcp::McpServerId,
        ) -> Result<
            Vec<McpDiscoveredResource>,
            capri_application::mcp_catalog::McpToolCatalogStoreFailure,
        > {
            self.resources
                .lock()
                .map(|resources| resources.get(server_id).cloned().unwrap_or_default())
                .map_err(|_| {
                    capri_application::mcp_catalog::McpToolCatalogStoreFailure::Unavailable
                })
        }

        fn replace_resource_snapshot(
            &self,
            server_id: &capri_domain::mcp::McpServerId,
            server_revision: u64,
            entries: &[McpDiscoveredResource],
        ) -> Result<(), capri_application::mcp_catalog::McpToolCatalogStoreFailure> {
            let mut seen = std::collections::BTreeSet::new();
            if entries.iter().any(|entry| {
                entry.server_id() != server_id
                    || entry.server_revision() != server_revision
                    || !seen.insert(entry.uri().to_owned())
            }) {
                return Err(
                    capri_application::mcp_catalog::McpToolCatalogStoreFailure::CorruptData,
                );
            }
            self.resources
                .lock()
                .map(|mut resources| {
                    resources.insert(server_id.clone(), entries.to_vec());
                })
                .map_err(|_| {
                    capri_application::mcp_catalog::McpToolCatalogStoreFailure::Unavailable
                })
        }

        fn update_resource_review(
            &self,
            entry: &McpDiscoveredResource,
            expected_revision: u64,
            expected_fingerprint: &str,
        ) -> Result<bool, capri_application::mcp_catalog::McpToolCatalogStoreFailure> {
            let mut resources = self.resources.lock().map_err(|_| {
                capri_application::mcp_catalog::McpToolCatalogStoreFailure::Unavailable
            })?;
            let Some(current) = resources
                .get_mut(entry.server_id())
                .and_then(|items| items.iter_mut().find(|item| item.uri() == entry.uri()))
            else {
                return Ok(false);
            };
            if current.revision() != expected_revision
                || current.content_fingerprint() != expected_fingerprint
                || current.review_state() != capri_domain::mcp_catalog::McpToolReviewState::Pending
            {
                return Ok(false);
            }
            *current = entry.clone();
            Ok(true)
        }

        fn get_execution_policy(
            &self,
            server_id: &capri_domain::mcp::McpServerId,
            remote_name: &str,
        ) -> Result<
            Option<capri_domain::mcp_policy::McpToolExecutionPolicy>,
            capri_application::mcp_catalog::McpToolCatalogStoreFailure,
        > {
            self.policies
                .lock()
                .map(|policies| {
                    policies
                        .get(&(server_id.clone(), remote_name.to_owned()))
                        .cloned()
                })
                .map_err(|_| {
                    capri_application::mcp_catalog::McpToolCatalogStoreFailure::Unavailable
                })
        }

        fn put_execution_policy(
            &self,
            policy: &capri_domain::mcp_policy::McpToolExecutionPolicy,
            expected_revision: Option<u64>,
        ) -> Result<bool, capri_application::mcp_catalog::McpToolCatalogStoreFailure> {
            let mut policies = self.policies.lock().map_err(|_| {
                capri_application::mcp_catalog::McpToolCatalogStoreFailure::Unavailable
            })?;
            let key = (policy.server_id().clone(), policy.remote_name().to_owned());
            match (policies.get(&key), expected_revision) {
                (None, None) if policy.revision() == 1 => {
                    policies.insert(key, policy.clone());
                    Ok(true)
                }
                (Some(current), Some(expected)) if current.revision() == expected => {
                    policies.insert(key, policy.clone());
                    Ok(true)
                }
                _ => Ok(false),
            }
        }
    }

    #[test]
    fn remote_resources_are_discovered_for_resources_only_servers_without_reads() {
        use crate::sqlite_mcp_server_registry::SqliteMcpServerRegistryStore;
        use capri_domain::mcp::McpServerId;
        use rusqlite::Connection;
        use std::io::{Read, Write};
        use std::net::{TcpListener, TcpStream};
        use std::sync::Arc;
        use std::thread;

        fn read_http_request(stream: &mut TcpStream) -> Vec<u8> {
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut request = Vec::new();
            let mut buffer = [0_u8; 4096];
            let mut header_end = None;
            let mut content_length = 0_usize;

            loop {
                let count = stream.read(&mut buffer).unwrap();
                assert!(count > 0, "HTTP client closed before completing a request");
                request.extend_from_slice(&buffer[..count]);
                if header_end.is_none()
                    && let Some(position) =
                        request.windows(4).position(|window| window == b"\r\n\r\n")
                {
                    let headers = String::from_utf8_lossy(&request[..position]);
                    content_length = headers
                        .lines()
                        .find_map(|line| {
                            let (name, value) = line.split_once(':')?;
                            name.eq_ignore_ascii_case("content-length")
                                .then(|| value.trim().parse::<usize>().ok())
                                .flatten()
                        })
                        .expect("RMCP request should carry Content-Length");
                    header_end = Some(position + 4);
                }
                if let Some(end) = header_end
                    && request.len() >= end + content_length
                {
                    return request;
                }
            }
        }

        fn write_json_response(stream: &mut TcpStream, body: serde_json::Value) {
            let body = body.to_string();
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            stream.write_all(response.as_bytes()).unwrap();
        }

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let registry_store =
            SqliteMcpServerRegistryStore::new(Connection::open_in_memory().unwrap()).unwrap();
        let registry = McpServerRegistryService::new(Arc::new(registry_store));
        let id = McpServerId::new("catalog-probe").unwrap();
        let server = registry
            .register_disabled(
                id.clone(),
                "Catalog probe",
                endpoint(&format!("http://127.0.0.1:{}/mcp", address.port())),
            )
            .unwrap();
        let permit = registry
            .authorize_connection_probe(&id, server.revision())
            .unwrap();
        let catalog = McpToolCatalogService::new(
            Arc::new(MemoryMcpToolCatalogStore::default()),
            registry.clone(),
        );

        let server_thread = thread::spawn(move || {
            for _ in 0..2 {
                let (mut stream, _) = listener.accept().unwrap();
                let request = read_http_request(&mut stream);
                let header_end = request
                    .windows(4)
                    .position(|window| window == b"\r\n\r\n")
                    .unwrap()
                    + 4;
                let request_json: serde_json::Value =
                    serde_json::from_slice(&request[header_end..]).unwrap();
                match request_json["method"].as_str().unwrap() {
                    "server/discover" => {
                        write_json_response(
                            &mut stream,
                            serde_json::json!({
                                "jsonrpc": "2.0",
                                "id": request_json["id"],
                                "result": {
                                    "resultType": "complete",
                                    "supportedVersions": ["2026-07-28"],
                                    "capabilities": {"resources": {}},
                                    "ttlMs": 0,
                                    "cacheScope": "private"
                                }
                            }),
                        );
                    }
                    "resources/list" => {
                        write_json_response(
                            &mut stream,
                            serde_json::json!({
                                "jsonrpc": "2.0",
                                "id": request_json["id"],
                                "result": {
                                    "resultType": "complete",
                                    "nextCursor": null,
                                    "ttlMs": 0,
                                    "cacheScope": "private",
                                    "resources": [{
                                        "uri": "capri://docs/overview",
                                        "name": "overview",
                                        "title": "Capri overview",
                                        "description": "Metadata-only resource fixture.",
                                        "mimeType": "text/markdown",
                                        "size": 256
                                    }]
                                }
                            }),
                        );
                    }
                    other => panic!("unexpected MCP request method: {other}"),
                }
            }
        });

        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let discovered = runtime
            .block_on(discover_streamable_http_tools(
                registry.clone(),
                catalog.clone(),
                permit,
            ))
            .unwrap();
        server_thread.join().unwrap();

        assert!(discovered.is_empty());
        assert!(
            catalog.list_for_server(&id).unwrap().is_empty(),
            "a resources-only server must not receive tools/list"
        );
        let resources = catalog
            .list_resource_summaries_by_server_id(id.as_str())
            .unwrap();
        assert_eq!(resources.len(), 1);
        assert_eq!(resources[0].uri, "capri://docs/overview");
        assert_eq!(resources[0].name, "overview");
        assert_eq!(
            resources[0].review_state,
            capri_application::mcp_catalog::McpToolReviewDisplayState::Pending
        );
        let approved_resource = catalog
            .review_resource_by_values(
                id.as_str(),
                "capri://docs/overview",
                resources[0].entry_revision,
                &resources[0].content_fingerprint,
                true,
            )
            .unwrap();
        assert_eq!(
            approved_resource.review_state,
            capri_application::mcp_catalog::McpToolReviewDisplayState::Approved
        );
        let still_disabled = registry.get_server(&id).unwrap().unwrap();
        assert_eq!(
            still_disabled.state(),
            capri_domain::mcp::McpServerState::Disabled
        );
    }

    fn run_discovery_with_listing_response(
        listing_response: String,
    ) -> Result<(), McpStreamableHttpFailure> {
        use crate::sqlite_mcp_server_registry::SqliteMcpServerRegistryStore;
        use capri_domain::mcp::McpServerId;
        use rusqlite::Connection;
        use std::io::{Read, Write};
        use std::net::{TcpListener, TcpStream};
        use std::sync::Arc;
        use std::thread;

        fn read_http_request(stream: &mut TcpStream) -> Vec<u8> {
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut request = Vec::new();
            let mut buffer = [0_u8; 4096];
            let mut header_end = None;
            let mut content_length = 0_usize;

            loop {
                let count = stream.read(&mut buffer).unwrap();
                assert!(count > 0, "HTTP client closed before completing a request");
                request.extend_from_slice(&buffer[..count]);
                if header_end.is_none()
                    && let Some(position) =
                        request.windows(4).position(|window| window == b"\r\n\r\n")
                {
                    let headers = String::from_utf8_lossy(&request[..position]);
                    content_length = headers
                        .lines()
                        .find_map(|line| {
                            let (name, value) = line.split_once(':')?;
                            name.eq_ignore_ascii_case("content-length")
                                .then(|| value.trim().parse::<usize>().ok())
                                .flatten()
                        })
                        .expect("RMCP request should carry Content-Length");
                    header_end = Some(position + 4);
                }
                if let Some(end) = header_end
                    && request.len() >= end + content_length
                {
                    return request;
                }
            }
        }

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let response_for_server = listing_response.clone();
        let server_thread = thread::spawn(move || {
            for stage in 0..2 {
                let (mut stream, _) = listener.accept().unwrap();
                let request = read_http_request(&mut stream);
                let header_end = request
                    .windows(4)
                    .position(|window| window == b"\r\n\r\n")
                    .unwrap();
                let headers = String::from_utf8_lossy(&request[..header_end]).to_ascii_lowercase();
                assert!(
                    !headers.lines().any(|line| {
                        line.starts_with("authorization:") || line.starts_with("cookie:")
                    }),
                    "the unauthenticated integration must not send credential material"
                );
                let body_start = header_end + 4;
                let request_json: serde_json::Value =
                    serde_json::from_slice(&request[body_start..]).unwrap();

                if stage == 0 {
                    assert_eq!(request_json["method"], "server/discover");
                    let response_body = serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": request_json["id"],
                        "result": {
                            "resultType": "complete",
                            "supportedVersions": ["2026-07-28"],
                            "capabilities": {"tools": {}},
                            "ttlMs": 0,
                            "cacheScope": "private"
                        }
                    })
                    .to_string();
                    let response = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        response_body.len(),
                        response_body
                    );
                    stream.write_all(response.as_bytes()).unwrap();
                } else {
                    assert_eq!(request_json["method"], "tools/list");
                    let _ = stream.write_all(response_for_server.as_bytes());
                }
            }

            if response_for_server.contains("The access token expired") {
                listener.set_nonblocking(true).unwrap();
                let retry_deadline = std::time::Instant::now() + Duration::from_millis(300);
                loop {
                    match listener.accept() {
                        Ok(_) => panic!("unexpected retry after expired-auth challenge"),
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                            if std::time::Instant::now() >= retry_deadline {
                                break;
                            }
                            thread::sleep(Duration::from_millis(5));
                        }
                        Err(error) => panic!("retry-check failed: {error}"),
                    }
                }
            }
        });

        let registry_store =
            SqliteMcpServerRegistryStore::new(Connection::open_in_memory().unwrap()).unwrap();
        let registry = McpServerRegistryService::new(Arc::new(registry_store));
        let id = McpServerId::new("negative-listing").unwrap();
        let server = registry
            .register_disabled(
                id.clone(),
                "Negative listing fixture",
                endpoint(&format!("http://127.0.0.1:{}/mcp", address.port())),
            )
            .unwrap();
        let permit = registry
            .authorize_connection_probe(&id, server.revision())
            .unwrap();
        let catalog = McpToolCatalogService::new(
            Arc::new(MemoryMcpToolCatalogStore::default()),
            registry.clone(),
        );

        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let result = runtime.block_on(discover_streamable_http_tools(
            registry.clone(),
            catalog.clone(),
            permit,
        ));
        server_thread.join().unwrap();

        assert!(
            catalog.list_for_server(&id).unwrap().is_empty(),
            "failed remote listings must never partially enter the review catalog"
        );
        let still_disabled = registry.get_server(&id).unwrap().unwrap();
        assert_eq!(
            still_disabled.state(),
            capri_domain::mcp::McpServerState::Disabled
        );
        result.map(|_| ())
    }

    fn listing_http_response(status: &str, body: &str) -> String {
        listing_http_response_with_headers(status, "", body)
    }

    fn listing_http_response_with_headers(status: &str, extra_headers: &str, body: &str) -> String {
        format!(
            "HTTP/1.1 {status}\r\n{extra_headers}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        )
    }

    #[test]
    fn unauthorized_mcp_response_fails_closed_without_sending_credentials() {
        let body = "{}";
        let response = listing_http_response("401 Unauthorized", body);
        assert_eq!(
            run_discovery_with_listing_response(response),
            Err(McpStreamableHttpFailure::ToolListingFailed)
        );
    }

    #[test]
    fn expired_bearer_challenge_fails_closed_without_credentials_or_retry() {
        let body = "{}";
        let challenge = concat!(
            "WWW-Authenticate: Bearer error=\"invalid_token\", ",
            "error_description=\"The access token expired\"\r\n"
        );
        let response = listing_http_response_with_headers("401 Unauthorized", challenge, body);

        assert_eq!(
            run_discovery_with_listing_response(response),
            Err(McpStreamableHttpFailure::ToolListingFailed)
        );
    }

    #[test]
    fn oversized_tools_list_response_is_rejected_without_catalog_commit() {
        let description = "x".repeat(MAX_JSON_RESPONSE_BYTES + 16 * 1024);
        let body = serde_json::json!({
            "jsonrpc": "2.0",
            "id": 2,
            "result": {
                "resultType": "complete",
                "nextCursor": null,
                "ttlMs": 0,
                "cacheScope": "private",
                "tools": [{
                    "name": "oversized",
                    "description": description,
                    "inputSchema": {
                        "type": "object",
                        "properties": {},
                        "additionalProperties": false
                    }
                }]
            }
        })
        .to_string();
        assert!(body.len() > MAX_JSON_RESPONSE_BYTES);

        let response = listing_http_response("200 OK", &body);
        assert_eq!(
            run_discovery_with_listing_response(response),
            Err(McpStreamableHttpFailure::ToolListingFailed)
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
}
