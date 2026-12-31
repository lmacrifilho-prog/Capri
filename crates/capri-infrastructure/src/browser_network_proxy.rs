//! Loopback CONNECT proxy that pins every browser tunnel to validated DNS results.
//!
//! WebView2 owns the TLS session; this proxy only forwards encrypted bytes. It resolves
//! each CONNECT authority once, rejects mixed/private/reserved answer sets, and dials
//! one of those exact SocketAddrs. No second DNS lookup is performed by the connector.
//! The proxy accepts HTTPS CONNECT on port 443 only; plain HTTP and arbitrary ports fail closed.

use crate::browser_navigation_policy::BrowserNavigationPolicy;
use capri_domain::mcp::McpServerEndpoint;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, ToSocketAddrs};
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt, copy_bidirectional};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Semaphore, watch};
use url::{Host, Url};

const MAX_CONCURRENT_TUNNELS: usize = 8;
const MAX_CONCURRENT_DNS_RESOLUTIONS: usize = 1;
const MAX_DNS_ANSWERS: usize = 32;
const MAX_CONNECT_HEADER_BYTES: usize = 8 * 1024;
const CONNECT_HEADER_TIMEOUT: Duration = Duration::from_secs(5);
const DNS_RESOLUTION_TIMEOUT: Duration = Duration::from_secs(5);
const UPSTREAM_CONNECT_TIMEOUT: Duration = Duration::from_secs(8);
const MAX_TUNNEL_LIFETIME: Duration = Duration::from_secs(30 * 60);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserProxyStartFailure {
    BindFailed,
    ListenerAddressUnavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProxyRequestFailure {
    InvalidRequest,
    MethodNotAllowed,
    ForbiddenDestination,
    DnsFailed,
    DnsTimedOut,
    UpstreamUnavailable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ConnectTarget {
    host: String,
    port: u16,
    literal_ip: Option<IpAddr>,
    endpoint: McpServerEndpoint,
}

/// Owns a loopback-only egress proxy for one isolated WebView2 session.
pub struct BrowserDnsPinnedProxy {
    address: SocketAddr,
    shutdown: watch::Sender<bool>,
}

impl std::fmt::Debug for BrowserDnsPinnedProxy {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("BrowserDnsPinnedProxy")
            .field("address", &self.address)
            .finish_non_exhaustive()
    }
}

impl BrowserDnsPinnedProxy {
    /// Binds only IPv4 loopback on an ephemeral port and starts the proxy task.
    pub async fn start() -> Result<Self, BrowserProxyStartFailure> {
        let listener = TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0)))
            .await
            .map_err(|_| BrowserProxyStartFailure::BindFailed)?;
        let address = listener
            .local_addr()
            .map_err(|_| BrowserProxyStartFailure::ListenerAddressUnavailable)?;
        if !address.ip().is_loopback() {
            return Err(BrowserProxyStartFailure::ListenerAddressUnavailable);
        }

        let (shutdown, receiver) = watch::channel(false);
        tokio::spawn(run_proxy(listener, receiver));
        Ok(Self { address, shutdown })
    }

    pub fn address(&self) -> SocketAddr {
        self.address
    }

    /// Chromium arguments required to force WebView2 HTTPS requests through this proxy.
    ///
    /// The explicit <-loopback> entry removes Chromium's implicit loopback bypass.
    /// QUIC and unproxied WebRTC UDP are disabled so those transports cannot silently
    /// skip the TCP CONNECT enforcement path.
    pub fn browser_arguments(&self) -> String {
        let arguments = format!(
            "--proxy-server=http://{} --proxy-bypass-list=<-loopback> --disable-quic --force-webrtc-ip-handling-policy=disable_non_proxied_udp",
            self.address
        );

        #[cfg(feature = "ci-browser-session-smoke")]
        let arguments = if std::env::var_os("CAPRI_CI_BROWSER_ENABLE_REMOTE_DEBUGGING").is_some() {
            with_ci_remote_debugging(arguments, true)
        } else {
            arguments
        };

        // This feature flag is used only by a separate Windows CI experiment.
        // It tests whether disabling local File System Access at the Blink
        // feature layer can safely complement legacy HTML chooser cancellation.
        #[cfg(feature = "ci-browser-session-smoke")]
        let arguments = if std::env::var_os("CAPRI_CI_BROWSER_DISABLE_LOCAL_FSA").is_some() {
            with_ci_local_file_system_access_disabled(arguments, true)
        } else {
            arguments
        };

        arguments
    }
}

#[cfg(any(feature = "ci-browser-session-smoke", test))]
fn with_ci_remote_debugging(arguments: String, enabled: bool) -> String {
    if enabled {
        format!(
            "{arguments} --remote-debugging-address=127.0.0.1 --remote-debugging-port=0 --remote-allow-origins=*"
        )
    } else {
        arguments
    }
}

#[cfg(any(feature = "ci-browser-session-smoke", test))]
fn with_ci_local_file_system_access_disabled(arguments: String, enabled: bool) -> String {
    if enabled {
        format!("{arguments} --disable-blink-features=FileSystemAccessLocal")
    } else {
        arguments
    }
}

impl Drop for BrowserDnsPinnedProxy {
    fn drop(&mut self) {
        let _ = self.shutdown.send(true);
    }
}

async fn run_proxy(listener: TcpListener, mut shutdown: watch::Receiver<bool>) {
    let capacity = Arc::new(Semaphore::new(MAX_CONCURRENT_TUNNELS));
    loop {
        let accepted = tokio::select! {
            changed = shutdown.changed() => {
                if changed.is_err() || *shutdown.borrow() {
                    break;
                }
                continue;
            }
            accepted = listener.accept() => accepted,
        };

        let Ok((stream, peer)) = accepted else {
            break;
        };

        // The listener is loopback-only. Reject unexpected peers defensively.
        if !peer.ip().is_loopback() {
            let mut stream = stream;
            reject(&mut stream, 403, "Forbidden").await;
            continue;
        }

        let permit = match Arc::clone(&capacity).try_acquire_owned() {
            Ok(permit) => permit,
            Err(_) => {
                let mut stream = stream;
                reject(&mut stream, 503, "Proxy Capacity Exhausted").await;
                continue;
            }
        };

        let child_shutdown = shutdown.clone();
        tokio::spawn(async move {
            let _permit = permit;
            let _ = serve_connect(stream, child_shutdown).await;
        });
    }
}

async fn serve_connect(mut client: TcpStream, mut shutdown: watch::Receiver<bool>) {
    let request = tokio::select! {
        changed = shutdown.changed() => {
            let _ = changed;
            return;
        }
        request = tokio::time::timeout(CONNECT_HEADER_TIMEOUT, read_connect_authority(&mut client)) => {
            match request {
                Ok(Ok(authority)) => authority,
                Ok(Err(ProxyRequestFailure::MethodNotAllowed)) => {
                    reject(&mut client, 405, "CONNECT Required").await;
                    return;
                }
                Ok(Err(_)) => {
                    reject(&mut client, 400, "Bad Request").await;
                    return;
                }
                Err(_) => {
                    reject(&mut client, 408, "Request Timeout").await;
                    return;
                }
            }
        }
    };

    let target = match parse_connect_target(&request) {
        Ok(target) => target,
        Err(ProxyRequestFailure::ForbiddenDestination) => {
            reject(&mut client, 403, "Forbidden").await;
            return;
        }
        Err(_) => {
            reject(&mut client, 400, "Bad Request").await;
            return;
        }
    };

    let marker_target = target.clone();
    let addresses = tokio::select! {
        changed = shutdown.changed() => {
            let _ = changed;
            return;
        }
        result = resolve_target_with_deadline(target) => match result {
            Ok(addresses) => addresses,
            Err(ProxyRequestFailure::DnsTimedOut) => {
                reject(&mut client, 504, "Gateway Timeout").await;
                return;
            }
            Err(ProxyRequestFailure::ForbiddenDestination) => {
                reject(&mut client, 403, "Forbidden").await;
                return;
            }
            Err(_) => {
                reject(&mut client, 502, "Bad Gateway").await;
                return;
            }
        }
    };

    let mut upstream = match connect_to_validated_address(&addresses).await {
        Ok(upstream) => upstream,
        Err(_) => {
            reject(&mut client, 502, "Bad Gateway").await;
            return;
        }
    };

    record_ci_proxy_tunnel(&marker_target);

    if client
        .write_all(b"HTTP/1.1 200 Connection Established\r\nProxy-Agent: Capri\r\n\r\n")
        .await
        .is_err()
    {
        return;
    }

    // TLS remains end-to-end between WebView2 and the remote host; only the TCP
    // socket destination is pinned here. A tunnel is bounded and stops with its session.
    tokio::select! {
        changed = shutdown.changed() => {
            let _ = changed;
        }
        _ = tokio::time::timeout(
            MAX_TUNNEL_LIFETIME,
            copy_bidirectional(&mut client, &mut upstream),
        ) => {}
    }
}

async fn read_connect_authority(stream: &mut TcpStream) -> Result<String, ProxyRequestFailure> {
    let mut bytes = Vec::with_capacity(512);
    let mut chunk = [0_u8; 512];

    loop {
        let count = stream
            .read(&mut chunk)
            .await
            .map_err(|_| ProxyRequestFailure::InvalidRequest)?;
        if count == 0 {
            return Err(ProxyRequestFailure::InvalidRequest);
        }
        bytes.extend_from_slice(&chunk[..count]);
        if bytes.len() > MAX_CONNECT_HEADER_BYTES {
            return Err(ProxyRequestFailure::InvalidRequest);
        }

        let Some(end) = bytes.windows(4).position(|window| window == b"\r\n\r\n") else {
            continue;
        };
        // The browser must wait for 200 before sending TLS bytes. Reject pipelined
        // data instead of forwarding an ambiguous prefix into the upstream tunnel.
        if end + 4 != bytes.len() {
            return Err(ProxyRequestFailure::InvalidRequest);
        }

        let header =
            std::str::from_utf8(&bytes[..end]).map_err(|_| ProxyRequestFailure::InvalidRequest)?;
        return parse_connect_header(header);
    }
}

fn parse_connect_header(header: &str) -> Result<String, ProxyRequestFailure> {
    let mut lines = header.split("\r\n");
    let request_line = lines.next().ok_or(ProxyRequestFailure::InvalidRequest)?;
    let mut parts = request_line.split_ascii_whitespace();
    let method = parts.next().ok_or(ProxyRequestFailure::InvalidRequest)?;
    let authority = parts.next().ok_or(ProxyRequestFailure::InvalidRequest)?;
    let version = parts.next().ok_or(ProxyRequestFailure::InvalidRequest)?;
    if parts.next().is_some() {
        return Err(ProxyRequestFailure::InvalidRequest);
    }
    if method != "CONNECT" {
        return Err(ProxyRequestFailure::MethodNotAllowed);
    }
    if version != "HTTP/1.1" && version != "HTTP/1.0" {
        return Err(ProxyRequestFailure::InvalidRequest);
    }

    let mut header_count = 0usize;
    let mut host_header: Option<&str> = None;
    let mut content_length_seen = false;
    for line in lines {
        header_count += 1;
        if header_count > 64 {
            return Err(ProxyRequestFailure::InvalidRequest);
        }
        if line.is_empty() {
            continue;
        }
        let (name, value) = line
            .split_once(':')
            .ok_or(ProxyRequestFailure::InvalidRequest)?;
        if name.is_empty()
            || !name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            || value
                .chars()
                .any(|character| character.is_control() && character != '\t')
        {
            return Err(ProxyRequestFailure::InvalidRequest);
        }
        if name.eq_ignore_ascii_case("host") && host_header.replace(value.trim()).is_some() {
            return Err(ProxyRequestFailure::InvalidRequest);
        }
        if name.eq_ignore_ascii_case("content-length") {
            if content_length_seen || value.trim() != "0" {
                return Err(ProxyRequestFailure::InvalidRequest);
            }
            content_length_seen = true;
        }
        if name.eq_ignore_ascii_case("transfer-encoding") {
            return Err(ProxyRequestFailure::InvalidRequest);
        }
    }

    let supplied_host = host_header.ok_or(ProxyRequestFailure::InvalidRequest)?;
    if !supplied_host.eq_ignore_ascii_case(authority) {
        return Err(ProxyRequestFailure::InvalidRequest);
    }
    Ok(authority.to_owned())
}

fn parse_connect_target(authority: &str) -> Result<ConnectTarget, ProxyRequestFailure> {
    if authority.is_empty()
        || authority.len() > 512
        || authority.contains('@')
        || authority.chars().any(char::is_control)
    {
        return Err(ProxyRequestFailure::InvalidRequest);
    }

    let parsed = Url::parse(&format!("https://{authority}/"))
        .map_err(|_| ProxyRequestFailure::InvalidRequest)?;
    if parsed.scheme() != "https"
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.path() != "/"
        || parsed.query().is_some()
        || parsed.fragment().is_some()
        || parsed.port_or_known_default() != Some(443)
    {
        return Err(ProxyRequestFailure::ForbiddenDestination);
    }

    let canonical_url = parsed.as_str();
    if !BrowserNavigationPolicy::permits_web_resource_url(canonical_url) {
        return Err(ProxyRequestFailure::ForbiddenDestination);
    }

    let (host, literal_ip) = match parsed.host().ok_or(ProxyRequestFailure::InvalidRequest)? {
        Host::Domain(domain) => (domain.to_owned(), None),
        Host::Ipv4(address) => (address.to_string(), Some(IpAddr::V4(address))),
        Host::Ipv6(address) => (address.to_string(), Some(IpAddr::V6(address))),
    };

    let endpoint = McpServerEndpoint::parse(canonical_url.to_owned())
        .map_err(|_| ProxyRequestFailure::ForbiddenDestination)?;

    Ok(ConnectTarget {
        host,
        port: 443,
        literal_ip,
        endpoint,
    })
}

fn dns_resolution_gate() -> Arc<Semaphore> {
    static GATE: OnceLock<Arc<Semaphore>> = OnceLock::new();
    GATE.get_or_init(|| Arc::new(Semaphore::new(MAX_CONCURRENT_DNS_RESOLUTIONS)))
        .clone()
}

/// Runs one blocking system-resolver call under a shared concurrency gate.
///
/// The permit belongs to the blocking closure, not the async waiter. If the
/// deadline expires, dropping the JoinHandle does not release the permit while
/// the operating-system resolver is still executing. This bounds abandoned
/// resolver workers even though the underlying call cannot be forcibly stopped.
async fn run_bounded_dns_lookup<F>(
    gate: Arc<Semaphore>,
    deadline: tokio::time::Instant,
    lookup: F,
) -> Result<Vec<SocketAddr>, ProxyRequestFailure>
where
    F: FnOnce() -> Result<Vec<SocketAddr>, ProxyRequestFailure> + Send + 'static,
{
    let permit = match tokio::time::timeout_at(deadline, gate.acquire_owned()).await {
        Ok(Ok(permit)) => permit,
        Ok(Err(_)) => return Err(ProxyRequestFailure::DnsFailed),
        Err(_) => return Err(ProxyRequestFailure::DnsTimedOut),
    };

    let task = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        lookup()
    });

    match tokio::time::timeout_at(deadline, task).await {
        Err(_) => Err(ProxyRequestFailure::DnsTimedOut),
        Ok(Err(_)) => Err(ProxyRequestFailure::DnsFailed),
        Ok(Ok(result)) => result,
    }
}

async fn resolve_target_with_deadline(
    target: ConnectTarget,
) -> Result<Vec<SocketAddr>, ProxyRequestFailure> {
    if let Some(ip) = target.literal_ip {
        let addresses = vec![SocketAddr::new(ip, target.port)];
        validate_resolved_addresses(&target, &addresses)?;
        return Ok(addresses);
    }

    let deadline = tokio::time::Instant::now() + DNS_RESOLUTION_TIMEOUT;
    run_bounded_dns_lookup(dns_resolution_gate(), deadline, move || {
        // The system resolver cannot be forcibly cancelled. Its permit remains
        // held until the blocking call exits, even after the async deadline.
        resolve_and_validate_target(&target)
    })
    .await
}

fn resolve_and_validate_target(
    target: &ConnectTarget,
) -> Result<Vec<SocketAddr>, ProxyRequestFailure> {
    let resolved = (target.host.as_str(), target.port)
        .to_socket_addrs()
        .map_err(|_| ProxyRequestFailure::DnsFailed)?;
    let addresses = collect_bounded_unique_addresses(resolved)?;
    validate_resolved_addresses(target, &addresses)?;
    Ok(addresses)
}

fn collect_bounded_unique_addresses<I>(resolved: I) -> Result<Vec<SocketAddr>, ProxyRequestFailure>
where
    I: IntoIterator<Item = SocketAddr>,
{
    let mut addresses = Vec::new();
    for address in resolved {
        if !addresses.contains(&address) {
            addresses.push(address);
            if addresses.len() > MAX_DNS_ANSWERS {
                return Err(ProxyRequestFailure::ForbiddenDestination);
            }
        }
    }

    if addresses.is_empty() {
        return Err(ProxyRequestFailure::DnsFailed);
    }

    addresses.sort_unstable();
    Ok(addresses)
}

fn validate_resolved_addresses(
    target: &ConnectTarget,
    addresses: &[SocketAddr],
) -> Result<(), ProxyRequestFailure> {
    if addresses.is_empty() {
        return Err(ProxyRequestFailure::DnsFailed);
    }
    let ips = addresses.iter().map(SocketAddr::ip).collect::<Vec<_>>();
    target
        .endpoint
        .validate_resolved_addresses(&ips)
        .map_err(|_| ProxyRequestFailure::ForbiddenDestination)
}

async fn connect_to_validated_address(
    addresses: &[SocketAddr],
) -> Result<TcpStream, ProxyRequestFailure> {
    let deadline = tokio::time::Instant::now() + UPSTREAM_CONNECT_TIMEOUT;
    for address in addresses {
        match tokio::time::timeout_at(deadline, TcpStream::connect(address)).await {
            Ok(Ok(stream)) => {
                // Connect directly to the validated SocketAddr. Never pass the
                // hostname to a connector that could resolve it a second time.
                if matches!(stream.peer_addr(), Ok(peer) if peer.ip() == address.ip()) {
                    return Ok(stream);
                }
                return Err(ProxyRequestFailure::UpstreamUnavailable);
            }
            Ok(Err(_)) => continue,
            Err(_) => break,
        }
    }
    Err(ProxyRequestFailure::UpstreamUnavailable)
}

fn record_ci_proxy_tunnel(target: &ConnectTarget) {
    #[cfg(feature = "ci-browser-session-smoke")]
    {
        use std::io::Write;
        use std::sync::{Mutex, OnceLock};

        static MARKER_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
        let Some(path) = std::env::var_os("CAPRI_CI_BROWSER_PROXY_RESULT_PATH") else {
            return;
        };
        let _guard = MARKER_LOCK
            .get_or_init(|| Mutex::new(()))
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let result = format!("target={}:{}\n", target.host, target.port);
        match std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
        {
            Ok(mut file) => {
                if let Err(error) = file.write_all(result.as_bytes()) {
                    eprintln!("Could not write CI Browser proxy marker: {error}");
                }
            }
            Err(error) => {
                eprintln!("Could not open CI Browser proxy marker: {error}");
            }
        }
    }
    #[cfg(not(feature = "ci-browser-session-smoke"))]
    {
        let _ = target;
    }
}

async fn reject(stream: &mut TcpStream, status: u16, reason: &str) {
    let response =
        format!("HTTP/1.1 {status} {reason}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    let _ = stream.write_all(response.as_bytes()).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn remote_debugging_is_absent_without_explicit_opt_in() {
        let arguments = "--proxy-server=http://127.0.0.1:43210".to_owned();
        assert_eq!(
            with_ci_remote_debugging(arguments.clone(), false),
            arguments
        );
    }

    #[test]
    fn remote_debugging_is_loopback_only_and_uses_an_ephemeral_port() {
        let arguments =
            with_ci_remote_debugging("--proxy-server=http://127.0.0.1:43210".to_owned(), true);
        assert!(arguments.contains("--remote-debugging-address=127.0.0.1"));
        assert!(arguments.contains("--remote-debugging-port=0"));
        assert!(arguments.contains("--remote-allow-origins=*"));
        assert!(!arguments.contains("--remote-debugging-address=0.0.0.0"));
    }

    #[test]
    fn local_file_system_access_remains_enabled_without_explicit_ci_opt_in() {
        let arguments = "--proxy-server=http://127.0.0.1:43210".to_owned();
        assert_eq!(
            with_ci_local_file_system_access_disabled(arguments.clone(), false),
            arguments
        );
    }

    #[test]
    fn local_file_system_access_can_be_disabled_for_the_isolated_ci_experiment() {
        let arguments = with_ci_local_file_system_access_disabled(
            "--proxy-server=http://127.0.0.1:43210".to_owned(),
            true,
        );
        assert!(arguments.contains("--disable-blink-features=FileSystemAccessLocal"));
        assert!(!arguments.contains("--disable-blink-features"));
    }

    #[test]
    fn connect_authority_requires_public_https_port_443() {
        let target = parse_connect_target("cdn.example.net:443").unwrap();
        assert_eq!(target.port, 443);
        assert_eq!(target.host, "cdn.example.net");
        assert_eq!(target.literal_ip, None);

        for rejected in [
            "localhost:443",
            "service.local:443",
            "printer.lan:443",
            "127.0.0.1:443",
            "10.0.0.1:443",
            "192.168.1.1:443",
            "[::1]:443",
            "[fc00::1]:443",
            "[2001:db8::1]:443",
            "cdn.example.net:80",
            "cdn.example.net:8443",
            "user@cdn.example.net:443",
            "cdn.example.net:443/path",
            "cdn.example.net:443?x=1",
        ] {
            assert!(
                parse_connect_target(rejected).is_err(),
                "unexpectedly accepted CONNECT authority {rejected}"
            );
        }
    }

    #[test]
    fn every_dns_answer_must_be_public_and_unicast() {
        let target = parse_connect_target("cdn.example.net:443").unwrap();
        let public = [
            "1.1.1.1:443".parse::<SocketAddr>().unwrap(),
            "[2606:4700:4700::1111]:443".parse::<SocketAddr>().unwrap(),
        ];
        assert!(validate_resolved_addresses(&target, &public).is_ok());

        for unsafe_address in [
            "10.0.0.1:443",
            "127.0.0.1:443",
            "169.254.1.1:443",
            "100.64.0.1:443",
            "192.0.2.1:443",
            "198.51.100.1:443",
            "203.0.113.1:443",
            "[::1]:443",
            "[fc00::1]:443",
            "[fe80::1]:443",
            "[2001:db8::1]:443",
            "[2002:7f00:1::1]:443",
            "[64:ff9b::7f00:1]:443",
            "[::ffff:127.0.0.1]:443",
        ] {
            let mixed = [public[0], unsafe_address.parse::<SocketAddr>().unwrap()];
            assert!(
                validate_resolved_addresses(&target, &mixed).is_err(),
                "unexpectedly accepted a mixed public/private DNS set containing {unsafe_address}"
            );
        }
    }

    #[test]
    fn ipv4_and_ipv6_literals_are_pinned_without_dns() {
        let ipv4 = parse_connect_target("1.1.1.1:443").unwrap();
        assert_eq!(ipv4.literal_ip, Some(IpAddr::V4(Ipv4Addr::new(1, 1, 1, 1))));

        let ipv6 = parse_connect_target("[2606:4700:4700::1111]:443").unwrap();
        assert!(matches!(ipv6.literal_ip, Some(IpAddr::V6(_))));
    }

    #[test]
    fn request_header_rejects_body_transfer_encoding_and_host_mismatch() {
        let valid = "CONNECT cdn.example.net:443 HTTP/1.1\r\nHost: cdn.example.net:443";
        assert_eq!(parse_connect_header(valid).unwrap(), "cdn.example.net:443");

        for header in [
            "CONNECT cdn.example.net:443 HTTP/1.1\r\nHost: cdn.example.net:443\r\nContent-Length: 1",
            "CONNECT cdn.example.net:443 HTTP/1.1\r\nHost: cdn.example.net:443\r\nTransfer-Encoding: chunked",
            "CONNECT cdn.example.net:443 HTTP/1.1\r\nHost: other.example.net:443",
            "CONNECT cdn.example.net:443 HTTP/1.1\r\nHost: cdn.example.net:443\r\nHost: other.example.net:443",
        ] {
            assert_eq!(
                parse_connect_header(header),
                Err(ProxyRequestFailure::InvalidRequest),
                "unexpectedly accepted malformed proxy headers"
            );
        }
    }

    #[test]
    fn loopback_proxy_denies_a_private_connect_target_before_dialing() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();

        runtime.block_on(async {
            let proxy = BrowserDnsPinnedProxy::start().await.unwrap();
            let mut client = TcpStream::connect(proxy.address()).await.unwrap();
            client
                .write_all(b"CONNECT 127.0.0.1:443 HTTP/1.1\r\nHost: 127.0.0.1:443\r\n\r\n")
                .await
                .unwrap();

            let mut response = Vec::new();
            let mut chunk = [0_u8; 256];
            loop {
                let count = tokio::time::timeout(Duration::from_secs(2), client.read(&mut chunk))
                    .await
                    .unwrap()
                    .unwrap();
                if count == 0 {
                    break;
                }
                response.extend_from_slice(&chunk[..count]);
                if response.windows(4).any(|window| window == b"\r\n\r\n") {
                    break;
                }
            }
            let response = String::from_utf8(response).unwrap();
            assert!(response.starts_with("HTTP/1.1 403 Forbidden"));
        });
    }

    #[test]
    fn dropping_proxy_stops_accepting_new_loopback_connections() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();

        runtime.block_on(async {
            let proxy = BrowserDnsPinnedProxy::start().await.unwrap();
            let address = proxy.address();
            drop(proxy);

            let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
            loop {
                match TcpStream::connect(address).await {
                    Err(_) => break,
                    Ok(mut stream) => {
                        // An accept can race with the shutdown notification. The accepted
                        // connection must still be closed, and the listener must eventually
                        // stop accepting any subsequent connection.
                        let mut byte = [0_u8; 1];
                        let closed = tokio::time::timeout(
                            Duration::from_millis(200),
                            stream.read(&mut byte),
                        )
                        .await
                        .is_ok_and(|result| matches!(result, Ok(0)));
                        if !closed {
                            assert!(
                                tokio::time::Instant::now() < deadline,
                                "proxy continued serving accepted connections after Drop"
                            );
                        }
                    }
                }

                assert!(
                    tokio::time::Instant::now() < deadline,
                    "proxy listener remained open after Drop"
                );
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        });
    }

    #[test]
    fn proxy_listener_is_bound_to_ipv4_loopback() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            let proxy = BrowserDnsPinnedProxy::start().await.unwrap();
            assert!(proxy.address().ip().is_loopback());
            assert!(proxy.address().is_ipv4());
            assert!(
                proxy
                    .browser_arguments()
                    .contains("--proxy-bypass-list=<-loopback>")
            );
            assert!(proxy.browser_arguments().contains("--disable-quic"));
        });
    }
    #[test]
    fn dns_timeout_keeps_the_single_worker_permit_until_the_os_lookup_exits() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();

        runtime.block_on(async {
            let gate = Arc::new(Semaphore::new(1));
            let (started_sender, started_receiver) = tokio::sync::oneshot::channel();
            let (release_sender, release_receiver) = std::sync::mpsc::channel();

            // The blocking worker signals that it has started, then remains
            // deliberately blocked until the test releases it. This makes the
            // permit-ownership assertion deterministic rather than sleep-based.
            let (first_result, started_result) = tokio::join!(
                run_bounded_dns_lookup(
                    Arc::clone(&gate),
                    tokio::time::Instant::now() + Duration::from_millis(100),
                    move || {
                        let _ = started_sender.send(());
                        release_receiver
                            .recv_timeout(Duration::from_secs(5))
                            .expect("test must release the blocking resolver worker");
                        Ok(Vec::new())
                    },
                ),
                async { tokio::time::timeout(Duration::from_secs(10), started_receiver).await }
            );

            started_result
                .expect("blocking resolver should start before the test deadline")
                .expect("blocking resolver start signal should be delivered");
            assert_eq!(first_result, Err(ProxyRequestFailure::DnsTimedOut));
            assert_eq!(
                gate.available_permits(),
                0,
                "timed-out async waiter must not release a permit owned by a live resolver"
            );

            let second_started = Arc::new(std::sync::atomic::AtomicBool::new(false));
            let second_started_in_lookup = Arc::clone(&second_started);
            let second = run_bounded_dns_lookup(
                Arc::clone(&gate),
                tokio::time::Instant::now() + Duration::from_millis(50),
                move || {
                    second_started_in_lookup.store(true, std::sync::atomic::Ordering::SeqCst);
                    Ok(Vec::new())
                },
            )
            .await;
            assert_eq!(second, Err(ProxyRequestFailure::DnsTimedOut));
            assert!(
                !second_started.load(std::sync::atomic::Ordering::SeqCst),
                "a second blocking resolver must not start while the first call is still running"
            );

            release_sender
                .send(())
                .expect("blocking resolver must still be waiting for release");
            let recovered = run_bounded_dns_lookup(
                Arc::clone(&gate),
                tokio::time::Instant::now() + Duration::from_secs(2),
                || Ok(Vec::new()),
            )
            .await;
            assert_eq!(recovered, Ok(Vec::new()));
            assert_eq!(gate.available_permits(), 1);
        });
    }

    #[test]
    fn dns_answer_collection_deduplicates_and_stops_at_the_configured_limit() {
        let unique = (1..=MAX_DNS_ANSWERS as u8 + 1)
            .map(|last| SocketAddr::new(IpAddr::V4(Ipv4Addr::new(198, 51, 100, last)), 443));
        assert_eq!(
            collect_bounded_unique_addresses(unique),
            Err(ProxyRequestFailure::ForbiddenDestination)
        );

        let duplicate = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(1, 1, 1, 1)), 443);
        let other = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(1, 0, 0, 1)), 443);
        let result = collect_bounded_unique_addresses([duplicate, duplicate, other]).unwrap();
        assert_eq!(result.len(), 2);
        assert!(result.contains(&duplicate));
        assert!(result.contains(&other));
    }
}
