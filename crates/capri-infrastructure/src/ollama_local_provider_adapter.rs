//! Adaptador de descoberta e verificação para uma instância Ollama local.
//!
//! O adaptador aceita somente HTTP em loopback. Não envia conteúdo de conversa,
//! não aceita credenciais e limita tamanho de resposta, timeout e destinos.
//! A descoberta é uma ação explícita do chamador e usa /api/version, /api/tags
//! e /api/show para não presumir modelos ou capabilities instalados.

use capri_application::provider_connection::{ProviderCancellation, ProviderConnectionAdapter};
use capri_application::provider_gateway::{
    AdapterValidation, ProviderConfigurationAdapter, ProviderFailure, ProviderFailureKind,
    ProviderModelDiscoveryAdapter,
};
use capri_domain::{
    AuthenticationRequirement, CapabilityStatus, ModelCapabilities, ModelId, ProviderEndpoint,
    ProviderId, ProviderModelDescriptor, ProviderModelKey,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use url::{Host, Url};

const OLLAMA_PROVIDER_ID: &str = "ollama";
const OLLAMA_DOCUMENTATION_URL: &str = "https://docs.ollama.com/api";
const DEFAULT_OLLAMA_PORT: u16 = 11434;
const MAX_RESPONSE_BYTES: usize = 2 * 1024 * 1024;
const MAX_DISCOVERED_MODELS: usize = 256;
const IO_POLL_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Debug, Clone)]
struct LocalEndpoint {
    addresses: Vec<SocketAddr>,
    host_header: String,
    base_path: String,
}

#[derive(Debug, Clone)]
struct CachedModel {
    api_revision: String,
    model_digest: String,
    capabilities: ModelCapabilities,
}

#[derive(Debug)]
pub struct OllamaLocalProviderAdapter {
    provider_id: ProviderId,
    discovered: Mutex<BTreeMap<(String, String), CachedModel>>,
}

impl Default for OllamaLocalProviderAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl OllamaLocalProviderAdapter {
    pub(crate) fn connect_local_endpoint(
        endpoint: &ProviderEndpoint,
        deadline: Instant,
    ) -> Result<(TcpStream, String), ProviderFailure> {
        let target = parse_local_endpoint(endpoint)?;
        let mut last_error = failure(ProviderFailureKind::Network, true);
        for address in target.addresses {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(failure(ProviderFailureKind::Timeout, false));
            }
            match TcpStream::connect_timeout(&address, remaining) {
                Ok(stream) => return Ok((stream, target.host_header)),
                Err(error) => {
                    last_error = if error.kind() == std::io::ErrorKind::TimedOut {
                        failure(ProviderFailureKind::Timeout, false)
                    } else {
                        failure(ProviderFailureKind::Network, true)
                    };
                }
            }
        }
        Err(last_error)
    }

    pub(crate) fn verify_profile_digest(
        &self,
        endpoint: &ProviderEndpoint,
        model_id: &str,
        expected_digest: &str,
        deadline: Instant,
    ) -> Result<(), ProviderFailure> {
        let tags = request_json(endpoint, "GET", "/api/tags", None, deadline, None)?;
        let current = model_digest_for_name(&tags, model_id)?;
        if current != expected_digest {
            return Err(failure(ProviderFailureKind::Validation, false));
        }
        Ok(())
    }

    pub fn new() -> Self {
        Self {
            provider_id: ProviderId::new(OLLAMA_PROVIDER_ID)
                .expect("the built-in Ollama provider identifier is valid"),
            discovered: Mutex::new(BTreeMap::new()),
        }
    }

    /// Descobre os modelos atualmente instalados na instância local.
    ///
    /// O resultado é um conjunto de candidatos observados, não uma decisão
    /// automática de suporte de produto. Cada modelo é consultado separadamente
    /// e recebe somente capabilities explicitamente retornadas pelo Ollama.
    pub fn discover_models(
        &self,
        endpoint: &ProviderEndpoint,
        timeout: Duration,
    ) -> Result<Vec<ProviderModelDescriptor>, ProviderFailure> {
        if timeout.is_zero() {
            return Err(failure(ProviderFailureKind::Timeout, false));
        }

        let deadline = Instant::now()
            .checked_add(timeout)
            .ok_or_else(|| failure(ProviderFailureKind::Timeout, false))?;
        let version = self.server_version(endpoint, deadline, None)?;
        let tags = request_json(endpoint, "GET", "/api/tags", None, deadline, None)?;
        let models = tags
            .get("models")
            .and_then(Value::as_array)
            .ok_or_else(|| failure(ProviderFailureKind::Validation, false))?;

        if models.len() > MAX_DISCOVERED_MODELS {
            return Err(failure(ProviderFailureKind::Validation, false));
        }

        let api_revision = format!("ollama/{version}");
        let verified_at = utc_calendar_date();
        let mut descriptors = Vec::with_capacity(models.len());
        let mut new_cache = BTreeMap::new();

        for model in models {
            if Instant::now() >= deadline {
                return Err(failure(ProviderFailureKind::Timeout, false));
            }

            let model_name = model
                .get("name")
                .or_else(|| model.get("model"))
                .and_then(Value::as_str)
                .filter(|name| !name.is_empty() && name.len() <= 160)
                .ok_or_else(|| failure(ProviderFailureKind::Validation, false))?;

            let model_digest = parse_model_digest(model)?;
            let model_id = ModelId::new(model_name.to_owned())
                .map_err(|_| failure(ProviderFailureKind::Validation, false))?;
            let show = self.show_model(endpoint, model_name, deadline, None)?;
            let capabilities = model_capabilities(&show);
            let key = ProviderModelKey::new(self.provider_id.clone(), model_id.clone());

            let descriptor = ProviderModelDescriptor::new(
                key,
                api_revision.clone(),
                OLLAMA_DOCUMENTATION_URL,
                verified_at.clone(),
                AuthenticationRequirement::None,
                capabilities,
            )
            .map_err(|_| failure(ProviderFailureKind::Validation, false))?
            .with_model_digest(Some(model_digest.clone()))
            .map_err(|_| failure(ProviderFailureKind::Validation, false))?;

            new_cache.insert(
                (endpoint.as_str().to_owned(), model_name.to_owned()),
                CachedModel {
                    api_revision: api_revision.clone(),
                    model_digest,
                    capabilities,
                },
            );
            descriptors.push(descriptor);
        }

        // Re-read the inventory after all /api/show calls. A mutable tag that
        // changed while metadata was collected must not produce a mixed snapshot.
        let tags_after = request_json(endpoint, "GET", "/api/tags", None, deadline, None)?;
        for ((_, model_name), discovered) in &new_cache {
            if model_digest_for_name(&tags_after, model_name)? != discovered.model_digest {
                return Err(failure(ProviderFailureKind::Validation, false));
            }
        }

        descriptors.sort_by(|left, right| {
            left.key()
                .model_id()
                .as_str()
                .cmp(right.key().model_id().as_str())
        });

        let mut cache = self
            .discovered
            .lock()
            .map_err(|_| failure(ProviderFailureKind::Internal, false))?;
        cache.retain(|(cached_endpoint, _), _| cached_endpoint != endpoint.as_str());
        cache.extend(new_cache);

        Ok(descriptors)
    }

    fn server_version(
        &self,
        endpoint: &ProviderEndpoint,
        deadline: Instant,
        cancellation: Option<&ProviderCancellation>,
    ) -> Result<String, ProviderFailure> {
        let response = request_json(
            endpoint,
            "GET",
            "/api/version",
            None,
            deadline,
            cancellation,
        )?;
        response
            .get("version")
            .and_then(Value::as_str)
            .filter(|version| !version.is_empty() && version.len() <= 80)
            .map(str::to_owned)
            .ok_or_else(|| failure(ProviderFailureKind::Validation, false))
    }

    fn show_model(
        &self,
        endpoint: &ProviderEndpoint,
        model_id: &str,
        deadline: Instant,
        cancellation: Option<&ProviderCancellation>,
    ) -> Result<Value, ProviderFailure> {
        request_json(
            endpoint,
            "POST",
            "/api/show",
            Some(json!({ "model": model_id, "verbose": false })),
            deadline,
            cancellation,
        )
    }
}

impl ProviderModelDiscoveryAdapter for OllamaLocalProviderAdapter {
    fn provider_id(&self) -> &ProviderId {
        &self.provider_id
    }

    fn discover_models(
        &self,
        endpoint: &ProviderEndpoint,
        timeout: Duration,
    ) -> Result<Vec<ProviderModelDescriptor>, ProviderFailure> {
        OllamaLocalProviderAdapter::discover_models(self, endpoint, timeout)
    }
}

impl ProviderConfigurationAdapter for OllamaLocalProviderAdapter {
    fn provider_id(&self) -> &ProviderId {
        &self.provider_id
    }

    /// A configuração é validada contra a última descoberta explícita.
    /// Este método não inicia I/O de rede.
    fn validate_configuration(
        &self,
        endpoint: &ProviderEndpoint,
        model_id: &str,
        timeout: Duration,
    ) -> Result<AdapterValidation, ProviderFailure> {
        if timeout.is_zero() {
            return Err(failure(ProviderFailureKind::Timeout, false));
        }

        let cache = self
            .discovered
            .lock()
            .map_err(|_| failure(ProviderFailureKind::Internal, false))?;
        let model = cache
            .get(&(endpoint.as_str().to_owned(), model_id.to_owned()))
            .ok_or_else(|| failure(ProviderFailureKind::Validation, false))?;

        Ok(AdapterValidation {
            api_revision: model.api_revision.clone(),
            model_digest: Some(model.model_digest.clone()),
            capabilities: model.capabilities,
        })
    }
}

impl ProviderConnectionAdapter for OllamaLocalProviderAdapter {
    fn provider_id(&self) -> &ProviderId {
        &self.provider_id
    }

    /// Verifica a identidade do servidor/modelo sem enviar mensagens.
    /// Credenciais são recusadas porque o adapter cobre apenas Ollama local.
    fn check_connection(
        &self,
        endpoint: &ProviderEndpoint,
        model_id: &str,
        secret: Option<&[u8]>,
        deadline: Instant,
        cancellation: &ProviderCancellation,
    ) -> Result<AdapterValidation, ProviderFailure> {
        if secret.is_some() {
            return Err(failure(ProviderFailureKind::Validation, false));
        }
        if cancellation.is_requested() {
            return Err(failure(ProviderFailureKind::Cancelled, false));
        }

        let version = self.server_version(endpoint, deadline, Some(cancellation))?;
        let tags = request_json(
            endpoint,
            "GET",
            "/api/tags",
            None,
            deadline,
            Some(cancellation),
        )?;
        let model_digest = model_digest_for_name(&tags, model_id)?;
        let show = self.show_model(endpoint, model_id, deadline, Some(cancellation))?;
        let tags_after = request_json(
            endpoint,
            "GET",
            "/api/tags",
            None,
            deadline,
            Some(cancellation),
        )?;
        if model_digest_for_name(&tags_after, model_id)? != model_digest {
            return Err(failure(ProviderFailureKind::Validation, false));
        }

        Ok(AdapterValidation {
            api_revision: format!("ollama/{version}"),
            model_digest: Some(model_digest),
            capabilities: model_capabilities(&show),
        })
    }
}

fn parse_model_digest(model: &Value) -> Result<String, ProviderFailure> {
    let digest = model
        .get("digest")
        .and_then(Value::as_str)
        .ok_or_else(|| failure(ProviderFailureKind::Validation, false))?;
    validate_ollama_digest(digest)?;
    Ok(format!("sha256:{digest}"))
}

fn model_digest_for_name(tags: &Value, model_id: &str) -> Result<String, ProviderFailure> {
    let models = tags
        .get("models")
        .and_then(Value::as_array)
        .ok_or_else(|| failure(ProviderFailureKind::Validation, false))?;
    let model = models
        .iter()
        .find(|candidate| {
            candidate
                .get("name")
                .or_else(|| candidate.get("model"))
                .and_then(Value::as_str)
                == Some(model_id)
        })
        .ok_or_else(|| failure(ProviderFailureKind::Validation, false))?;
    parse_model_digest(model)
}

fn validate_ollama_digest(digest: &str) -> Result<(), ProviderFailure> {
    let hash = digest;
    if hash.len() != 64
        || !hash
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err(failure(ProviderFailureKind::Validation, false));
    }
    Ok(())
}

fn model_capabilities(show: &Value) -> ModelCapabilities {
    let Some(capabilities) = show.get("capabilities").and_then(Value::as_array) else {
        return ModelCapabilities::unknown();
    };

    let has = |name: &str| {
        capabilities
            .iter()
            .any(|capability| capability.as_str() == Some(name))
    };

    let status = |name: &str| {
        if has(name) {
            CapabilityStatus::Supported
        } else {
            CapabilityStatus::Unsupported
        }
    };

    ModelCapabilities {
        streaming: CapabilityStatus::Unknown,
        tool_calling: status("tools"),
        structured_output: CapabilityStatus::Unknown,
        multimodal_input: status("vision"),
        multimodal_output: CapabilityStatus::Unknown,
        cancellation: CapabilityStatus::Unknown,
    }
}

fn parse_local_endpoint(endpoint: &ProviderEndpoint) -> Result<LocalEndpoint, ProviderFailure> {
    let parsed = Url::parse(endpoint.as_str())
        .map_err(|_| failure(ProviderFailureKind::Validation, false))?;

    if parsed.scheme() != "http"
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.query().is_some()
        || parsed.fragment().is_some()
        || (parsed.path() != "/" && !parsed.path().is_empty())
    {
        return Err(failure(ProviderFailureKind::Validation, false));
    }

    let port = parsed.port().unwrap_or(DEFAULT_OLLAMA_PORT);
    let (addresses, host_header) = match parsed.host() {
        Some(Host::Domain(domain)) if domain.eq_ignore_ascii_case("localhost") => (
            vec![
                SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port),
                SocketAddr::new(IpAddr::V6(Ipv6Addr::LOCALHOST), port),
            ],
            format!("localhost:{port}"),
        ),
        Some(Host::Ipv4(address)) if address.is_loopback() => (
            vec![SocketAddr::new(IpAddr::V4(address), port)],
            format!("{address}:{port}"),
        ),
        Some(Host::Ipv6(address)) if address.is_loopback() => (
            vec![SocketAddr::new(IpAddr::V6(address), port)],
            format!("[{address}]:{port}"),
        ),
        _ => return Err(failure(ProviderFailureKind::Validation, false)),
    };

    Ok(LocalEndpoint {
        addresses,
        host_header,
        base_path: String::new(),
    })
}

fn request_json(
    endpoint: &ProviderEndpoint,
    method: &str,
    suffix: &str,
    body: Option<Value>,
    deadline: Instant,
    cancellation: Option<&ProviderCancellation>,
) -> Result<Value, ProviderFailure> {
    if cancellation.is_some_and(ProviderCancellation::is_requested) {
        return Err(failure(ProviderFailureKind::Cancelled, false));
    }

    let target = parse_local_endpoint(endpoint)?;
    let body = body
        .map(|value| serde_json::to_vec(&value))
        .transpose()
        .map_err(|_| failure(ProviderFailureKind::Internal, false))?
        .unwrap_or_default();
    let request_path = format!("{}{suffix}", target.base_path);

    let request = format!(
        "{method} {request_path} HTTP/1.1\r\nHost: {}\r\nAccept: application/json\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        target.host_header,
        body.len()
    );

    let mut last_error = failure(ProviderFailureKind::Network, true);
    for address in target.addresses {
        if cancellation.is_some_and(ProviderCancellation::is_requested) {
            return Err(failure(ProviderFailureKind::Cancelled, false));
        }

        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(failure(ProviderFailureKind::Timeout, false));
        }

        let mut stream = match TcpStream::connect_timeout(&address, remaining) {
            Ok(stream) => stream,
            Err(error) => {
                last_error = if error.kind() == std::io::ErrorKind::TimedOut {
                    failure(ProviderFailureKind::Timeout, false)
                } else {
                    failure(ProviderFailureKind::Network, true)
                };
                continue;
            }
        };

        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(failure(ProviderFailureKind::Timeout, false));
        }
        stream
            .set_write_timeout(Some(remaining))
            .map_err(|_| failure(ProviderFailureKind::Network, true))?;
        stream
            .write_all(request.as_bytes())
            .and_then(|_| stream.write_all(&body))
            .map_err(|error| {
                if error.kind() == std::io::ErrorKind::TimedOut {
                    failure(ProviderFailureKind::Timeout, false)
                } else {
                    failure(ProviderFailureKind::Network, true)
                }
            })?;

        let raw_response = read_response(&mut stream, deadline, cancellation)?;
        let (status, response_body) = decode_http_response(&raw_response)?;
        if !(200..300).contains(&status) {
            return Err(http_status_failure(status));
        }

        return serde_json::from_slice(&response_body)
            .map_err(|_| failure(ProviderFailureKind::Validation, false));
    }

    Err(last_error)
}

fn read_response(
    stream: &mut TcpStream,
    deadline: Instant,
    cancellation: Option<&ProviderCancellation>,
) -> Result<Vec<u8>, ProviderFailure> {
    let mut response = Vec::new();
    let mut chunk = [0_u8; 8192];

    loop {
        if cancellation.is_some_and(ProviderCancellation::is_requested) {
            return Err(failure(ProviderFailureKind::Cancelled, false));
        }

        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(failure(ProviderFailureKind::Timeout, false));
        }
        stream
            .set_read_timeout(Some(remaining.min(IO_POLL_INTERVAL)))
            .map_err(|_| failure(ProviderFailureKind::Network, true))?;

        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(read) => {
                response.extend_from_slice(&chunk[..read]);
                if response.len() > MAX_RESPONSE_BYTES {
                    return Err(failure(ProviderFailureKind::Validation, false));
                }
                if response_has_complete_content_length(&response)? {
                    break;
                }
            }
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::TimedOut
                        | std::io::ErrorKind::WouldBlock
                        | std::io::ErrorKind::Interrupted
                ) =>
            {
                continue;
            }
            Err(_) => return Err(failure(ProviderFailureKind::Network, true)),
        }
    }

    Ok(response)
}

fn response_has_complete_content_length(response: &[u8]) -> Result<bool, ProviderFailure> {
    let Some(header_end) = find_subsequence(response, b"\r\n\r\n") else {
        return Ok(false);
    };
    let header = std::str::from_utf8(&response[..header_end])
        .map_err(|_| failure(ProviderFailureKind::Validation, false))?;
    if header.lines().any(|line| {
        line.to_ascii_lowercase()
            .starts_with("transfer-encoding: chunked")
    }) {
        return Ok(false);
    }

    let content_length = header.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.eq_ignore_ascii_case("content-length")
            .then(|| value.trim().parse::<usize>().ok())
            .flatten()
    });
    Ok(content_length.is_some_and(|length| response.len() >= header_end + 4 + length))
}

fn decode_http_response(raw: &[u8]) -> Result<(u16, Vec<u8>), ProviderFailure> {
    let header_end = find_subsequence(raw, b"\r\n\r\n")
        .ok_or_else(|| failure(ProviderFailureKind::Validation, false))?;
    let header = std::str::from_utf8(&raw[..header_end])
        .map_err(|_| failure(ProviderFailureKind::Validation, false))?;
    let status = header
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|value| value.parse::<u16>().ok())
        .ok_or_else(|| failure(ProviderFailureKind::Validation, false))?;
    let body = &raw[header_end + 4..];

    let chunked = header.lines().any(|line| {
        line.to_ascii_lowercase()
            .starts_with("transfer-encoding: chunked")
    });
    if chunked {
        return Ok((status, decode_chunked_body(body)?));
    }

    let content_length = header.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.eq_ignore_ascii_case("content-length")
            .then(|| value.trim().parse::<usize>().ok())
            .flatten()
    });

    match content_length {
        Some(length) if length <= MAX_RESPONSE_BYTES && body.len() >= length => {
            Ok((status, body[..length].to_vec()))
        }
        Some(_) => Err(failure(ProviderFailureKind::Validation, false)),
        None if body.len() <= MAX_RESPONSE_BYTES => Ok((status, body.to_vec())),
        None => Err(failure(ProviderFailureKind::Validation, false)),
    }
}

fn decode_chunked_body(mut body: &[u8]) -> Result<Vec<u8>, ProviderFailure> {
    let mut decoded = Vec::new();
    loop {
        let line_end = find_subsequence(body, b"\r\n")
            .ok_or_else(|| failure(ProviderFailureKind::Validation, false))?;
        let size_line = std::str::from_utf8(&body[..line_end])
            .map_err(|_| failure(ProviderFailureKind::Validation, false))?;
        let size_text = size_line.split(';').next().unwrap_or_default().trim();
        let size = usize::from_str_radix(size_text, 16)
            .map_err(|_| failure(ProviderFailureKind::Validation, false))?;
        body = &body[line_end + 2..];

        if size == 0 {
            return Ok(decoded);
        }
        if size > MAX_RESPONSE_BYTES
            || decoded.len().saturating_add(size) > MAX_RESPONSE_BYTES
            || body.len() < size + 2
            || &body[size..size + 2] != b"\r\n"
        {
            return Err(failure(ProviderFailureKind::Validation, false));
        }

        decoded.extend_from_slice(&body[..size]);
        body = &body[size + 2..];
    }
}

fn find_subsequence(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn http_status_failure(status: u16) -> ProviderFailure {
    match status {
        401 => failure(ProviderFailureKind::Authentication, false),
        403 => failure(ProviderFailureKind::Authorization, false),
        429 => failure(ProviderFailureKind::RateLimit, true),
        400..=499 => failure(ProviderFailureKind::Validation, false),
        500..=599 => failure(ProviderFailureKind::Provider, true),
        _ => failure(ProviderFailureKind::Provider, false),
    }
}

fn failure(kind: ProviderFailureKind, retryable: bool) -> ProviderFailure {
    ProviderFailure::new(kind, retryable)
}

fn utc_calendar_date() -> String {
    let days = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
        / 86_400;
    let z = days + 719_468;
    let era = z / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_part = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_part + 2) / 5 + 1;
    let month = month_part + if month_part < 10 { 3 } else { -9 };
    year += if month <= 2 { 1 } else { 0 };
    format!("{year:04}-{month:02}-{day:02}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::net::TcpListener;
    use std::sync::mpsc;
    use std::thread;
    use std::thread::JoinHandle;

    fn endpoint_for_server() -> (ProviderEndpoint, TcpListener) {
        let listener =
            TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("loopback listener should bind");
        let address = listener.local_addr().unwrap();
        let endpoint = ProviderEndpoint::parse(format!("http://{address}"))
            .expect("loopback endpoint should be valid");
        (endpoint, listener)
    }

    fn read_fake_request(stream: &TcpStream) -> (String, String) {
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut request_line = String::new();
        reader.read_line(&mut request_line).unwrap();

        let mut content_length = 0_usize;
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            if line == "\r\n" || line.is_empty() {
                break;
            }
            if let Some((name, value)) = line.split_once(':')
                && name.eq_ignore_ascii_case("content-length")
            {
                content_length = value.trim().parse().unwrap_or(0);
            }
        }

        let mut body = vec![0; content_length];
        reader.read_exact(&mut body).unwrap();
        (request_line, String::from_utf8(body).unwrap())
    }

    fn fake_response(stream: &mut TcpStream, status: u16, body: &str) {
        let reason = if status == 200 { "OK" } else { "Error" };
        let response = format!(
            "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(response.as_bytes()).unwrap();
        stream.flush().unwrap();
    }

    fn fake_ollama(
        responses: Vec<(u16, String)>,
    ) -> (ProviderEndpoint, JoinHandle<Vec<(String, String)>>) {
        let (endpoint, listener) = endpoint_for_server();
        let worker = thread::spawn(move || {
            let mut requests = Vec::new();
            for (status, body) in responses {
                let (mut stream, _) = listener.accept().unwrap();
                requests.push(read_fake_request(&stream));
                fake_response(&mut stream, status, &body);
            }
            requests
        });
        (endpoint, worker)
    }

    fn fake_silent_server(
        delay: Duration,
    ) -> (
        ProviderEndpoint,
        mpsc::Receiver<()>,
        JoinHandle<(String, String)>,
    ) {
        let (endpoint, listener) = endpoint_for_server();
        let (request_seen_tx, request_seen_rx) = mpsc::channel();
        let worker = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let request = read_fake_request(&stream);
            request_seen_tx.send(()).unwrap();
            thread::sleep(delay);
            request
        });
        (endpoint, request_seen_rx, worker)
    }

    fn fake_truncated_server() -> (ProviderEndpoint, JoinHandle<(String, String)>) {
        let (endpoint, listener) = endpoint_for_server();
        let worker = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let request = read_fake_request(&stream);
            let body = r#"{"version":"0.13.0"}"#;
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len() + 12
            );
            stream.write_all(response.as_bytes()).unwrap();
            stream.flush().unwrap();
            request
        });
        (endpoint, worker)
    }

    fn discovery_responses() -> Vec<(u16, String)> {
        vec![
            (200, r#"{"version":"0.13.0"}"#.to_owned()),
            (
                200,
                r#"{"models":[{"name":"qwen3.5:2b","model":"qwen3.5:2b","digest":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}]}"#.to_owned(),
            ),
            (
                200,
                r#"{"capabilities":["completion","tools","vision"]}"#.to_owned(),
            ),
            (
                200,
                r#"{"models":[{"name":"qwen3.5:2b","model":"qwen3.5:2b","digest":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}]}"#.to_owned(),
            ),
        ]
    }

    #[test]
    fn local_connection_test_rechecks_server_and_model_without_chat_content() {
        let mut responses = discovery_responses();
        responses.push((200, r#"{"version":"0.13.0"}"#.to_owned()));
        responses.push((
            200,
            r#"{"models":[{"name":"qwen3.5:2b","model":"qwen3.5:2b","digest":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}]}"#.to_owned(),
        ));
        responses.push((
            200,
            r#"{"capabilities":["completion","tools","vision"]}"#.to_owned(),
        ));
        responses.push((
            200,
            r#"{"models":[{"name":"qwen3.5:2b","model":"qwen3.5:2b","digest":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}]}"#.to_owned(),
        ));
        let (endpoint, worker) = fake_ollama(responses);
        let adapter = OllamaLocalProviderAdapter::new();
        adapter
            .discover_models(&endpoint, Duration::from_secs(3))
            .expect("discovery should seed the local candidate");

        let evidence = adapter
            .check_connection(
                &endpoint,
                "qwen3.5:2b",
                None,
                Instant::now() + Duration::from_secs(3),
                &ProviderCancellation::new(),
            )
            .expect("connection test should verify server and model identity");
        let requests = worker.join().unwrap();

        assert_eq!(requests.len(), 8);
        assert!(requests[4].0.starts_with("GET /api/version "));
        assert!(requests[5].0.starts_with("GET /api/tags "));
        assert!(requests[6].0.starts_with("POST /api/show "));
        assert!(requests[6].1.contains("qwen3.5:2b"));
        assert!(requests[6].1.contains("verbose"));
        assert!(requests[7].0.starts_with("GET /api/tags "));
        assert!(!requests.iter().any(|(_, body)| body.contains("messages")));
        assert_eq!(evidence.api_revision, "ollama/0.13.0");
        assert_eq!(
            evidence.model_digest.as_deref(),
            Some("sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
        );
        assert_eq!(
            evidence.capabilities.tool_calling,
            CapabilityStatus::Supported
        );
        assert_eq!(
            evidence.capabilities.multimodal_input,
            CapabilityStatus::Supported
        );
    }

    #[test]
    fn discovery_rejects_models_without_an_immutable_digest() {
        let (endpoint, worker) = fake_ollama(vec![
            (200, r#"{"version":"0.13.0"}"#.to_owned()),
            (200, r#"{"models":[{"name":"qwen3.5:2b"}]}"#.to_owned()),
        ]);
        let error = OllamaLocalProviderAdapter::new()
            .discover_models(&endpoint, Duration::from_secs(2))
            .expect_err("a model without a digest must not enter the local catalog");
        assert_eq!(error.kind(), ProviderFailureKind::Validation);
        worker.join().unwrap();
    }

    #[test]
    fn discovery_rejects_tag_digest_that_changes_during_model_inspection() {
        let (endpoint, worker) = fake_ollama(vec![
            (200, r#"{"version":"0.13.0"}"#.to_owned()),
            (200, r#"{"models":[{"name":"qwen3.5:2b","digest":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}]}"#.to_owned()),
            (200, r#"{"capabilities":["completion"]}"#.to_owned()),
            (200, r#"{"models":[{"name":"qwen3.5:2b","digest":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"}]}"#.to_owned()),
        ]);
        let error = OllamaLocalProviderAdapter::new()
            .discover_models(&endpoint, Duration::from_secs(2))
            .expect_err("discovery must reject a tag that changes during metadata inspection");
        assert_eq!(error.kind(), ProviderFailureKind::Validation);
        worker.join().unwrap();
    }

    #[test]
    fn discovers_versioned_models_and_only_explicit_capabilities() {
        let (endpoint, worker) = fake_ollama(discovery_responses());
        let adapter = OllamaLocalProviderAdapter::new();

        let models = adapter
            .discover_models(&endpoint, Duration::from_secs(2))
            .expect("local model discovery should succeed");

        let cached = adapter
            .validate_configuration(&endpoint, "qwen3.5:2b", Duration::from_secs(2))
            .expect("discovery snapshot should permit local configuration validation");
        assert_eq!(cached.api_revision, "ollama/0.13.0");
        assert_eq!(
            cached.capabilities.tool_calling,
            CapabilityStatus::Supported
        );

        let requests = worker.join().unwrap();
        assert_eq!(requests.len(), 4);
        assert!(requests[0].0.starts_with("GET /api/version "));
        assert!(requests[1].0.starts_with("GET /api/tags "));
        assert!(requests[2].0.starts_with("POST /api/show "));
        assert!(requests[2].1.contains("qwen3.5:2b"));
        assert!(requests[3].0.starts_with("GET /api/tags "));

        assert_eq!(models.len(), 1);
        assert_eq!(models[0].key().provider_id().as_str(), "ollama");
        assert_eq!(models[0].key().model_id().as_str(), "qwen3.5:2b");
        assert_eq!(models[0].api_revision(), "ollama/0.13.0");
        assert_eq!(models[0].documentation_url(), OLLAMA_DOCUMENTATION_URL);
        assert_eq!(
            models[0].capabilities().tool_calling,
            CapabilityStatus::Supported
        );
        assert_eq!(
            models[0].capabilities().multimodal_input,
            CapabilityStatus::Supported
        );
        assert_eq!(
            models[0].capabilities().structured_output,
            CapabilityStatus::Unknown
        );
        assert_eq!(
            models[0].capabilities().cancellation,
            CapabilityStatus::Unknown
        );
    }

    #[test]
    fn absent_capability_metadata_remains_unknown() {
        assert_eq!(
            model_capabilities(&json!({})).tool_calling,
            CapabilityStatus::Unknown
        );
        assert_eq!(
            model_capabilities(&json!({})).multimodal_input,
            CapabilityStatus::Unknown
        );
    }

    #[test]
    fn explicit_capability_list_marks_only_unlisted_known_features_unsupported() {
        let capabilities = model_capabilities(&json!({
            "capabilities": ["completion", "vision"]
        }));

        assert_eq!(capabilities.streaming, CapabilityStatus::Unknown);
        assert_eq!(capabilities.tool_calling, CapabilityStatus::Unsupported);
        assert_eq!(capabilities.structured_output, CapabilityStatus::Unknown);
        assert_eq!(capabilities.multimodal_input, CapabilityStatus::Supported);
        assert_eq!(capabilities.multimodal_output, CapabilityStatus::Unknown);
        assert_eq!(capabilities.cancellation, CapabilityStatus::Unknown);
    }

    #[test]
    fn configuration_validation_requires_a_recent_discovery_snapshot() {
        let adapter = OllamaLocalProviderAdapter::new();
        let endpoint = ProviderEndpoint::parse("http://127.0.0.1:11434").unwrap();
        let result =
            adapter.validate_configuration(&endpoint, "qwen3.5:2b", Duration::from_secs(5));
        assert_eq!(result.unwrap_err().kind(), ProviderFailureKind::Validation);
    }

    #[test]
    fn remote_and_https_endpoints_are_rejected_before_network_access() {
        let adapter = OllamaLocalProviderAdapter::new();
        let endpoint = ProviderEndpoint::parse("https://ollama.com/api").unwrap();
        let result = adapter.discover_models(&endpoint, Duration::from_secs(1));
        assert_eq!(result.unwrap_err().kind(), ProviderFailureKind::Validation);

        let path_endpoint = ProviderEndpoint::parse("http://127.0.0.1:11434/api").unwrap();
        let path_result = adapter.discover_models(&path_endpoint, Duration::from_secs(1));
        assert_eq!(
            path_result.unwrap_err().kind(),
            ProviderFailureKind::Validation
        );
    }

    #[test]
    fn local_connection_test_refuses_credentials_and_honors_pre_cancelled_request() {
        let adapter = OllamaLocalProviderAdapter::new();
        let endpoint = ProviderEndpoint::parse("http://127.0.0.1:11434").unwrap();
        let deadline = Instant::now() + Duration::from_secs(1);
        let cancellation = ProviderCancellation::new();
        cancellation.request();

        let cancelled =
            adapter.check_connection(&endpoint, "qwen3.5:2b", None, deadline, &cancellation);
        assert_eq!(
            cancelled.unwrap_err().kind(),
            ProviderFailureKind::Cancelled
        );

        let credentialed = adapter.check_connection(
            &endpoint,
            "qwen3.5:2b",
            Some(b"not-accepted"),
            deadline,
            &ProviderCancellation::new(),
        );
        assert_eq!(
            credentialed.unwrap_err().kind(),
            ProviderFailureKind::Validation
        );
    }

    #[test]
    fn http_statuses_are_mapped_to_safe_failure_categories() {
        assert_eq!(
            http_status_failure(401).kind(),
            ProviderFailureKind::Authentication
        );
        assert_eq!(
            http_status_failure(403).kind(),
            ProviderFailureKind::Authorization
        );
        assert_eq!(
            http_status_failure(429).kind(),
            ProviderFailureKind::RateLimit
        );
        assert_eq!(
            http_status_failure(503).kind(),
            ProviderFailureKind::Provider
        );
    }

    #[test]
    fn transport_maps_http_failures_without_exposing_response_bodies() {
        let cases = [
            (401, ProviderFailureKind::Authentication, false),
            (403, ProviderFailureKind::Authorization, false),
            (429, ProviderFailureKind::RateLimit, true),
            (422, ProviderFailureKind::Validation, false),
            (503, ProviderFailureKind::Provider, true),
        ];

        for (status, expected_kind, expected_retryable) in cases {
            let marker = "private-provider-response-marker";
            let body = format!(r#"{{"error":"{marker}"}}"#);
            let (endpoint, worker) = fake_ollama(vec![(status, body)]);
            let error = request_json(
                &endpoint,
                "GET",
                "/api/version",
                None,
                Instant::now() + Duration::from_secs(2),
                None,
            )
            .expect_err("non-success HTTP status must be rejected");

            assert_eq!(error.kind(), expected_kind);
            assert_eq!(error.retryable(), expected_retryable);
            assert!(!error.actionable_message().contains(marker));
            worker.join().unwrap();
        }
    }

    #[test]
    fn closed_loopback_port_reports_platform_network_or_timeout_failure() {
        let (endpoint, listener) = endpoint_for_server();
        drop(listener);

        let error = request_json(
            &endpoint,
            "GET",
            "/api/version",
            None,
            Instant::now() + Duration::from_secs(2),
            None,
        )
        .expect_err("closed loopback port must produce a network error");

        // Windows and Unix can surface a refused local TCP connection
        // differently. Both classifications are actionable; only Network
        // is retryable, while an actual connect timeout is not.
        assert!(matches!(
            error.kind(),
            ProviderFailureKind::Network | ProviderFailureKind::Timeout
        ));
        assert_eq!(
            error.retryable(),
            error.kind() == ProviderFailureKind::Network
        );
    }

    #[test]
    fn invalid_json_and_invalid_version_schema_are_rejected() {
        let (endpoint, worker) = fake_ollama(vec![(200, "not-json".to_owned())]);
        let invalid_json = request_json(
            &endpoint,
            "GET",
            "/api/version",
            None,
            Instant::now() + Duration::from_secs(2),
            None,
        )
        .unwrap_err();
        assert_eq!(invalid_json.kind(), ProviderFailureKind::Validation);
        worker.join().unwrap();

        let (endpoint, worker) = fake_ollama(vec![(200, "{}".to_owned())]);
        let invalid_schema = OllamaLocalProviderAdapter::new()
            .discover_models(&endpoint, Duration::from_secs(2))
            .unwrap_err();
        assert_eq!(invalid_schema.kind(), ProviderFailureKind::Validation);
        worker.join().unwrap();
    }

    #[test]
    fn truncated_content_length_response_is_rejected() {
        let (endpoint, worker) = fake_truncated_server();
        let error = request_json(
            &endpoint,
            "GET",
            "/api/version",
            None,
            Instant::now() + Duration::from_secs(2),
            None,
        )
        .unwrap_err();
        assert_eq!(error.kind(), ProviderFailureKind::Validation);
        worker.join().unwrap();
    }

    #[test]
    fn response_timeout_is_classified_by_the_real_transport() {
        let (endpoint, _request_seen, worker) = fake_silent_server(Duration::from_millis(250));
        let error = request_json(
            &endpoint,
            "GET",
            "/api/version",
            None,
            Instant::now() + Duration::from_millis(70),
            None,
        )
        .unwrap_err();
        assert_eq!(error.kind(), ProviderFailureKind::Timeout);
        worker.join().unwrap();
    }

    #[test]
    fn cancellation_during_response_read_is_observed_by_the_transport() {
        let (endpoint, request_seen, worker) = fake_silent_server(Duration::from_millis(300));
        let cancellation = ProviderCancellation::new();
        let thread_cancellation = cancellation.clone();
        let thread_endpoint = endpoint.clone();
        let client = thread::spawn(move || {
            request_json(
                &thread_endpoint,
                "GET",
                "/api/version",
                None,
                Instant::now() + Duration::from_secs(2),
                Some(&thread_cancellation),
            )
        });

        request_seen
            .recv_timeout(Duration::from_secs(2))
            .expect("fake server should receive the request before cancellation");
        assert!(cancellation.request());
        let error = client.join().unwrap().unwrap_err();
        assert_eq!(error.kind(), ProviderFailureKind::Cancelled);
        worker.join().unwrap();
    }

    #[test]
    fn utc_date_is_a_valid_calendar_date() {
        let date = utc_calendar_date();
        let parsed = date.split('-').collect::<Vec<_>>();
        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[0].len(), 4);
        assert_eq!(parsed[1].len(), 2);
        assert_eq!(parsed[2].len(), 2);
    }
}
