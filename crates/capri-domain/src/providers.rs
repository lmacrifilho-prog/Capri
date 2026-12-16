//! Tipos de domínio para configuração segura de provedores e modelos.
//!
//! Este módulo não contém transporte de rede nem persiste credenciais. A lista
//! de modelos suportados começa vazia: capabilities só existem após evidência
//! explícita e datada de um provider/model/endpoint.

use std::collections::BTreeMap;
use std::fmt;
use std::net::IpAddr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProviderValueError(pub &'static str);

impl fmt::Display for ProviderValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for ProviderValueError {}

fn validate_identifier(value: &str, max_len: usize) -> Result<(), ProviderValueError> {
    if value.is_empty() || value.len() > max_len {
        return Err(ProviderValueError("identificador vazio ou acima do limite"));
    }
    let mut chars = value.chars();
    let first = chars.next().expect("non-empty was checked");
    if !first.is_ascii_alphanumeric()
        || !chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | '/' | ':'))
        || value.chars().any(char::is_control)
    {
        return Err(ProviderValueError("identificador contém caracteres inválidos"));
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProviderId(String);

impl ProviderId {
    pub fn new(value: impl Into<String>) -> Result<Self, ProviderValueError> {
        let value = value.into();
        if value.is_empty()
            || value.len() > 64
            || !value
                .chars()
                .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || matches!(ch, '-' | '_'))
            || !value.chars().next().is_some_and(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit())
        {
            return Err(ProviderValueError("provider_id deve usar letras minúsculas, números, hífen ou underscore"));
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ModelId(String);

impl ModelId {
    pub fn new(value: impl Into<String>) -> Result<Self, ProviderValueError> {
        let value = value.into();
        validate_identifier(&value, 160)?;
        if value.trim() != value {
            return Err(ProviderValueError("model_id não pode conter espaços externos"));
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProfileId(String);

impl ProfileId {
    pub fn new(value: impl Into<String>) -> Result<Self, ProviderValueError> {
        let value = value.into();
        if value.is_empty()
            || value.len() > 80
            || !value
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_'))
        {
            return Err(ProviderValueError("profile_id inválido"));
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Referência opaca ao cofre do sistema. Não representa nem contém o segredo.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct SecretReference(String);

impl SecretReference {
    pub fn new(value: impl Into<String>) -> Result<Self, ProviderValueError> {
        let value = value.into();
        if value.is_empty()
            || value.len() > 200
            || !value.is_ascii()
            || value.chars().any(char::is_control)
        {
            return Err(ProviderValueError("referência de segredo inválida"));
        }
        Ok(Self(value))
    }

    /// Identificador opaco usado como chave de entrada no SecretStore.
    /// Não é o valor da credencial e não deve ser tratado como segredo.
    pub fn as_store_key(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for SecretReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretReference([redacted])")
    }
}

/// URL de endpoint validada antes de alcançar uma camada de transporte.
///
/// HTTPS é obrigatório para hosts remotos. HTTP só é aceito para localhost,
/// 127.0.0.1 ou ::1; a exceção é necessária para serviços locais explícitos.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProviderEndpoint(String);

impl ProviderEndpoint {
    pub fn parse(value: impl Into<String>) -> Result<Self, ProviderValueError> {
        let value = value.into();
        if value.is_empty()
            || value.len() > 2048
            || !value.is_ascii()
            || value.chars().any(|ch| ch.is_control() || ch.is_whitespace())
            || value.contains('\\')
            || value.contains('?')
            || value.contains('#')
        {
            return Err(ProviderValueError("endpoint inválido: formato, tamanho ou caracteres não permitidos"));
        }

        let (scheme, rest) = value
            .split_once("://")
            .ok_or(ProviderValueError("endpoint precisa ser uma URL absoluta"))?;
        if scheme != "https" && scheme != "http" {
            return Err(ProviderValueError("endpoint aceita somente HTTPS ou HTTP local"));
        }

        let authority_end = rest.find('/').unwrap_or(rest.len());
        let authority = &rest[..authority_end];
        let path = &rest[authority_end..];
        if authority.is_empty()
            || authority.contains('@')
            || authority.contains('%')
            || path.split('/').any(|part| part == "." || part == "..")
            || path.to_ascii_lowercase().contains("%2e")
            || path.to_ascii_lowercase().contains("%2f")
        {
            return Err(ProviderValueError("endpoint contém autoridade ou caminho inválido"));
        }

        let (host, port) = split_host_port(authority)?;
        validate_host(host)?;
        if let Some(port) = port {
            let parsed = port
                .parse::<u16>()
                .map_err(|_| ProviderValueError("porta do endpoint deve estar entre 1 e 65535"))?;
            if parsed == 0 {
                return Err(ProviderValueError("porta do endpoint deve estar entre 1 e 65535"));
            }
        }

        if scheme == "http" && !is_explicit_loopback(host) {
            return Err(ProviderValueError("HTTP sem TLS é permitido somente para loopback local"));
        }

        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn split_host_port(authority: &str) -> Result<(&str, Option<&str>), ProviderValueError> {
    if authority.starts_with('[') {
        let end = authority
            .find(']')
            .ok_or(ProviderValueError("endereço IPv6 inválido"))?;
        let host = &authority[1..end];
        let remainder = &authority[end + 1..];
        if remainder.is_empty() {
            return Ok((host, None));
        }
        let port = remainder
            .strip_prefix(':')
            .ok_or(ProviderValueError("autoridade IPv6 contém sufixo inválido"))?;
        if port.is_empty() {
            return Err(ProviderValueError("porta vazia"));
        }
        return Ok((host, Some(port)));
    }

    match authority.matches(':').count() {
        0 => Ok((authority, None)),
        1 => {
            let (host, port) = authority
                .rsplit_once(':')
                .ok_or(ProviderValueError("autoridade inválida"))?;
            if host.is_empty() || port.is_empty() {
                return Err(ProviderValueError("host ou porta vazios"));
            }
            Ok((host, Some(port)))
        }
        _ => Err(ProviderValueError("endereços IPv6 devem usar colchetes")),
    }
}

fn validate_host(host: &str) -> Result<(), ProviderValueError> {
    if host.parse::<IpAddr>().is_ok() {
        return Ok(());
    }
    if host.is_empty() || host.len() > 253 || !host.is_ascii() {
        return Err(ProviderValueError("host do endpoint inválido"));
    }
    for label in host.split('.') {
        if label.is_empty()
            || label.len() > 63
            || label.starts_with('-')
            || label.ends_with('-')
            || !label
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
        {
            return Err(ProviderValueError("host DNS do endpoint inválido"));
        }
    }
    Ok(())
}

fn is_explicit_loopback(host: &str) -> bool {
    host.eq_ignore_ascii_case("localhost")
        || host == "127.0.0.1"
        || host == "::1"
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthenticationRequirement {
    None,
    SecretReferenceRequired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapabilityStatus {
    Unknown,
    Supported,
    Unsupported,
}

/// Valores Unknown são deliberados; ausência de evidência não significa suporte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelCapabilities {
    pub streaming: CapabilityStatus,
    pub tool_calling: CapabilityStatus,
    pub structured_output: CapabilityStatus,
    pub multimodal_input: CapabilityStatus,
    pub multimodal_output: CapabilityStatus,
    pub cancellation: CapabilityStatus,
}

impl ModelCapabilities {
    pub const fn unknown() -> Self {
        Self {
            streaming: CapabilityStatus::Unknown,
            tool_calling: CapabilityStatus::Unknown,
            structured_output: CapabilityStatus::Unknown,
            multimodal_input: CapabilityStatus::Unknown,
            multimodal_output: CapabilityStatus::Unknown,
            cancellation: CapabilityStatus::Unknown,
        }
    }
}

impl Default for ModelCapabilities {
    fn default() -> Self {
        Self::unknown()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ProviderModelKey {
    provider_id: ProviderId,
    model_id: ModelId,
}

impl ProviderModelKey {
    pub fn new(provider_id: ProviderId, model_id: ModelId) -> Self {
        Self { provider_id, model_id }
    }

    pub fn provider_id(&self) -> &ProviderId {
        &self.provider_id
    }

    pub fn model_id(&self) -> &ModelId {
        &self.model_id
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderModelDescriptor {
    key: ProviderModelKey,
    api_revision: String,
    documentation_url: String,
    verified_at: String,
    authentication: AuthenticationRequirement,
    capabilities: ModelCapabilities,
}

impl ProviderModelDescriptor {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        key: ProviderModelKey,
        api_revision: impl Into<String>,
        documentation_url: impl Into<String>,
        verified_at: impl Into<String>,
        authentication: AuthenticationRequirement,
        capabilities: ModelCapabilities,
    ) -> Result<Self, ProviderValueError> {
        let api_revision = api_revision.into();
        let documentation_url = documentation_url.into();
        let verified_at = verified_at.into();
        if api_revision.is_empty() || api_revision.len() > 80 {
            return Err(ProviderValueError("revisão de API vazia ou inválida"));
        }
        let docs_endpoint = ProviderEndpoint::parse(documentation_url.clone())?;
        if !docs_endpoint.as_str().starts_with("https://") {
            return Err(ProviderValueError("documentação do provider precisa usar HTTPS"));
        }
        if verified_at.len() < 10 || !verified_at.is_ascii() {
            return Err(ProviderValueError("verified_at precisa conter data ISO 8601"));
        }
        Ok(Self {
            key,
            api_revision,
            documentation_url,
            verified_at,
            authentication,
            capabilities,
        })
    }

    pub fn key(&self) -> &ProviderModelKey {
        &self.key
    }

    pub fn api_revision(&self) -> &str {
        &self.api_revision
    }

    pub fn documentation_url(&self) -> &str {
        &self.documentation_url
    }

    pub fn verified_at(&self) -> &str {
        &self.verified_at
    }

    pub fn authentication(&self) -> AuthenticationRequirement {
        self.authentication
    }

    pub fn capabilities(&self) -> ModelCapabilities {
        self.capabilities
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogError {
    DuplicateProviderModel,
}

#[derive(Debug, Default, Clone)]
pub struct SupportedModelCatalog {
    entries: BTreeMap<ProviderModelKey, ProviderModelDescriptor>,
}

impl SupportedModelCatalog {
    pub fn insert(&mut self, descriptor: ProviderModelDescriptor) -> Result<(), CatalogError> {
        let key = descriptor.key().clone();
        if self.entries.contains_key(&key) {
            return Err(CatalogError::DuplicateProviderModel);
        }
        self.entries.insert(key, descriptor);
        Ok(())
    }

    pub fn get(&self, key: &ProviderModelKey) -> Option<&ProviderModelDescriptor> {
        self.entries.get(key)
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderProfileState {
    AwaitingConnectionTest,
    Ready,
    Disabled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderProfile {
    id: ProfileId,
    display_name: String,
    key: ProviderModelKey,
    endpoint: ProviderEndpoint,
    secret_reference: Option<SecretReference>,
    request_timeout_seconds: u16,
    state: ProviderProfileState,
}

impl ProviderProfile {
    #[allow(clippy::too_many_arguments)]
    pub fn new_awaiting_connection_test(
        id: ProfileId,
        display_name: impl Into<String>,
        key: ProviderModelKey,
        endpoint: ProviderEndpoint,
        secret_reference: Option<SecretReference>,
        request_timeout_seconds: u16,
    ) -> Result<Self, ProviderValueError> {
        let display_name = display_name.into();
        if display_name.trim().is_empty()
            || display_name.len() > 120
            || display_name.trim() != display_name
            || display_name.chars().any(char::is_control)
        {
            return Err(ProviderValueError("nome do perfil vazio ou inválido"));
        }
        if !(1..=600).contains(&request_timeout_seconds) {
            return Err(ProviderValueError("timeout deve estar entre 1 e 600 segundos"));
        }
        Ok(Self {
            id,
            display_name,
            key,
            endpoint,
            secret_reference,
            request_timeout_seconds,
            state: ProviderProfileState::AwaitingConnectionTest,
        })
    }

    pub fn id(&self) -> &ProfileId {
        &self.id
    }

    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    pub fn key(&self) -> &ProviderModelKey {
        &self.key
    }

    pub fn endpoint(&self) -> &ProviderEndpoint {
        &self.endpoint
    }

    pub fn secret_reference(&self) -> Option<&SecretReference> {
        self.secret_reference.as_ref()
    }

    pub fn request_timeout_seconds(&self) -> u16 {
        self.request_timeout_seconds
    }

    pub fn state(&self) -> ProviderProfileState {
        self.state
    }

    pub fn mark_ready_after_connection_test(&mut self) {
        self.state = ProviderProfileState::Ready;
    }

    pub fn disable(&mut self) {
        self.state = ProviderProfileState::Disabled;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_key() -> ProviderModelKey {
        ProviderModelKey::new(
            ProviderId::new("local-ollama").unwrap(),
            ModelId::new("qwen3.5:2b").unwrap(),
        )
    }

    #[test]
    fn accepts_https_remote_and_explicit_local_http_endpoints() {
        assert!(ProviderEndpoint::parse("https://api.example.com/v1").is_ok());
        assert!(ProviderEndpoint::parse("http://localhost:11434").is_ok());
        assert!(ProviderEndpoint::parse("http://127.0.0.1:11434/api").is_ok());
        assert!(ProviderEndpoint::parse("http://[::1]:11434").is_ok());
    }

    #[test]
    fn rejects_remote_plain_http_and_credential_bearing_urls() {
        for endpoint in [
            "http://api.example.com/v1",
            "https://user:pass@api.example.com/v1",
            "https://api.example.com/v1?api_key=secret",
            "https://api.example.com/v1#fragment",
            "https://api.example.com/../admin",
            "https://api.example.com:0/v1",
            "https://api.example.com:65536/v1",
            "https://api.example.com:bad/v1",
            "ftp://api.example.com/v1",
            "https://",
        ] {
            assert!(ProviderEndpoint::parse(endpoint).is_err(), "accepted {endpoint}");
        }
    }

    #[test]
    fn rejects_unbracketed_ipv6_and_non_loopback_http_addresses() {
        assert!(ProviderEndpoint::parse("http://192.168.1.10:11434").is_err());
        assert!(ProviderEndpoint::parse("http://127.0.0.2:11434").is_err());
        assert!(ProviderEndpoint::parse("http://::1:11434").is_err());
    }

    #[test]
    fn model_capabilities_are_unknown_until_explicitly_verified() {
        let capabilities = ModelCapabilities::default();
        assert_eq!(capabilities.streaming, CapabilityStatus::Unknown);
        assert_eq!(capabilities.tool_calling, CapabilityStatus::Unknown);
        assert_eq!(capabilities.structured_output, CapabilityStatus::Unknown);
        assert_eq!(capabilities.multimodal_input, CapabilityStatus::Unknown);
        assert_eq!(capabilities.multimodal_output, CapabilityStatus::Unknown);
        assert_eq!(capabilities.cancellation, CapabilityStatus::Unknown);
    }

    #[test]
    fn catalog_starts_empty_and_rejects_duplicate_provider_model_pairs() {
        let mut catalog = SupportedModelCatalog::default();
        assert!(catalog.is_empty());
        let descriptor = ProviderModelDescriptor::new(
            valid_key(),
            "api-v1",
            "https://docs.example.com/provider",
            "2026-12-16",
            AuthenticationRequirement::SecretReferenceRequired,
            ModelCapabilities::unknown(),
        )
        .unwrap();
        catalog.insert(descriptor.clone()).unwrap();
        assert_eq!(catalog.len(), 1);
        assert_eq!(
            catalog.insert(descriptor),
            Err(CatalogError::DuplicateProviderModel)
        );
    }

    #[test]
    fn secret_reference_debug_output_never_contains_reference_value() {
        let reference = SecretReference::new("capri/provider/local-ollama/default").unwrap();
        let rendered = format!("{reference:?}");
        assert!(!rendered.contains("local-ollama"));
        assert!(rendered.contains("redacted"));
    }

    #[test]
    fn profile_requires_bounded_timeout_and_starts_unactivated() {
        let profile = ProviderProfile::new_awaiting_connection_test(
            ProfileId::new("primary-provider").unwrap(),
            "Provider local",
            valid_key(),
            ProviderEndpoint::parse("http://localhost:11434").unwrap(),
            None,
            60,
        )
        .unwrap();
        assert_eq!(profile.state(), ProviderProfileState::AwaitingConnectionTest);
        assert!(ProviderProfile::new_awaiting_connection_test(
            ProfileId::new("bad-timeout").unwrap(),
            "Invalid timeout",
            valid_key(),
            ProviderEndpoint::parse("http://localhost:11434").unwrap(),
            None,
            0,
        )
        .is_err());
    }
}
