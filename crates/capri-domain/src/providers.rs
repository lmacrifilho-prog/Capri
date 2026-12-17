//! Tipos de domínio para configuração segura de provedores e modelos.
//!
//! Este módulo não contém transporte de rede nem persiste credenciais. A lista
//! de modelos suportados começa vazia: capabilities só existem após evidência
//! explícita e datada de um provider/model/endpoint.

use std::collections::BTreeMap;
use std::fmt;
use url::{Host, Url};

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
        return Err(ProviderValueError(
            "identificador contém caracteres inválidos",
        ));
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
            || !value
                .chars()
                .next()
                .is_some_and(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit())
        {
            return Err(ProviderValueError(
                "provider_id deve usar letras minúsculas, números, hífen ou underscore",
            ));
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
            return Err(ProviderValueError(
                "model_id não pode conter espaços externos",
            ));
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
            || !value.chars().all(|ch| {
                ch.is_ascii_lowercase()
                    || ch.is_ascii_digit()
                    || matches!(ch, '-' | '_' | '.' | '/')
            })
            || !value
                .chars()
                .next()
                .is_some_and(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit())
        {
            return Err(ProviderValueError(
                "referência de segredo deve ser uma chave canônica ASCII em minúsculas",
            ));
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
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct ProviderEndpoint(String);

impl fmt::Debug for ProviderEndpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Endpoint paths can contain tenant identifiers or accidentally embedded
        // credentials. Keep derived Debug output safe for profiles and evidence.
        f.write_str("ProviderEndpoint([redacted])")
    }
}

impl ProviderEndpoint {
    pub fn parse(value: impl Into<String>) -> Result<Self, ProviderValueError> {
        let value = value.into();
        if value.is_empty()
            || value.len() > 2048
            || !value.is_ascii()
            || value
                .chars()
                .any(|ch| ch.is_control() || ch.is_whitespace())
            || value.contains('\\')
            || value.contains('?')
            || value.contains('#')
        {
            return Err(ProviderValueError(
                "endpoint inválido: formato, tamanho ou caracteres não permitidos",
            ));
        }

        let (_, rest) = value
            .split_once("://")
            .ok_or(ProviderValueError("endpoint precisa ser uma URL absoluta"))?;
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
            return Err(ProviderValueError(
                "endpoint contém autoridade ou caminho inválido",
            ));
        }

        let parsed =
            Url::parse(&value).map_err(|_| ProviderValueError("endpoint não é uma URL válida"))?;
        if parsed.scheme() != "https" && parsed.scheme() != "http" {
            return Err(ProviderValueError(
                "endpoint aceita somente HTTPS ou HTTP local",
            ));
        }
        if !parsed.username().is_empty()
            || parsed.password().is_some()
            || parsed.query().is_some()
            || parsed.fragment().is_some()
        {
            return Err(ProviderValueError(
                "endpoint não pode conter credenciais, query ou fragmento",
            ));
        }
        if parsed.port() == Some(0) {
            return Err(ProviderValueError(
                "porta do endpoint deve estar entre 1 e 65535",
            ));
        }

        let is_loopback = match parsed.host() {
            Some(Host::Domain(host)) => host.eq_ignore_ascii_case("localhost"),
            Some(Host::Ipv4(host)) => host == std::net::Ipv4Addr::LOCALHOST,
            Some(Host::Ipv6(host)) => host == std::net::Ipv6Addr::LOCALHOST,
            None => false,
        };
        if parsed.scheme() == "http" && !is_loopback {
            return Err(ProviderValueError(
                "HTTP sem TLS é permitido somente para loopback local",
            ));
        }

        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthenticationRequirement {
    None,
    SecretReferenceRequired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CapabilityStatus {
    #[default]
    Unknown,
    Supported,
    Unsupported,
}

/// Valores Unknown são deliberados; ausência de evidência não significa suporte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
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

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ProviderModelKey {
    provider_id: ProviderId,
    model_id: ModelId,
}

impl ProviderModelKey {
    pub fn new(provider_id: ProviderId, model_id: ModelId) -> Self {
        Self {
            provider_id,
            model_id,
        }
    }

    pub fn provider_id(&self) -> &ProviderId {
        &self.provider_id
    }

    pub fn model_id(&self) -> &ModelId {
        &self.model_id
    }
}

fn is_valid_iso_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes
            .iter()
            .enumerate()
            .any(|(index, byte)| !matches!(index, 4 | 7) && !byte.is_ascii_digit())
    {
        return false;
    }

    let year = u16::from(bytes[0] - b'0') * 1000
        + u16::from(bytes[1] - b'0') * 100
        + u16::from(bytes[2] - b'0') * 10
        + u16::from(bytes[3] - b'0');
    let month = (bytes[5] - b'0') * 10 + (bytes[6] - b'0');
    let day = (bytes[8] - b'0') * 10 + (bytes[9] - b'0');

    if year == 0 || !(1..=12).contains(&month) || day == 0 {
        return false;
    }

    let leap_year = year % 400 == 0 || (year % 4 == 0 && year % 100 != 0);
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap_year => 29,
        2 => 28,
        _ => return false,
    };

    day <= days_in_month
}

fn validate_model_digest(value: &str) -> Result<(), ProviderValueError> {
    let Some(hash) = value.strip_prefix("sha256:") else {
        return Err(ProviderValueError("model digest precisa usar sha256"));
    };
    if hash.len() != 64
        || !hash
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(ProviderValueError("model digest SHA-256 inválido"));
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderModelDescriptor {
    key: ProviderModelKey,
    model_digest: Option<String>,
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
            return Err(ProviderValueError(
                "documentação do provider precisa usar HTTPS",
            ));
        }
        if !is_valid_iso_date(&verified_at) {
            return Err(ProviderValueError(
                "verified_at precisa ser uma data de calendário válida no formato YYYY-MM-DD",
            ));
        }
        Ok(Self {
            key,
            model_digest: None,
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

    pub fn model_digest(&self) -> Option<&str> {
        self.model_digest.as_deref()
    }

    pub fn with_model_digest(
        mut self,
        model_digest: Option<String>,
    ) -> Result<Self, ProviderValueError> {
        if let Some(digest) = model_digest.as_deref() {
            validate_model_digest(digest)?;
        }
        self.model_digest = model_digest;
        Ok(self)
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
    model_digest: Option<String>,
    secret_reference: Option<SecretReference>,
    request_timeout_seconds: u16,
    revision: u64,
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
            return Err(ProviderValueError(
                "timeout deve estar entre 1 e 600 segundos",
            ));
        }
        Ok(Self {
            id,
            display_name,
            key,
            endpoint,
            model_digest: None,
            secret_reference,
            request_timeout_seconds,
            revision: 1,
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

    pub fn model_digest(&self) -> Option<&str> {
        self.model_digest.as_deref()
    }

    pub fn with_model_digest(
        mut self,
        model_digest: Option<String>,
    ) -> Result<Self, ProviderValueError> {
        if let Some(digest) = model_digest.as_deref() {
            validate_model_digest(digest)?;
        }
        self.model_digest = model_digest;
        Ok(self)
    }

    pub fn secret_reference(&self) -> Option<&SecretReference> {
        self.secret_reference.as_ref()
    }

    pub fn request_timeout_seconds(&self) -> u16 {
        self.request_timeout_seconds
    }

    /// Monotonic profile revision. Any edit invalidates evidence from older revisions.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Restores a validated revision from the persistent repository.
    pub fn with_persisted_revision(mut self, revision: u64) -> Result<Self, ProviderValueError> {
        if revision == 0 {
            return Err(ProviderValueError("revisão de perfil inválida"));
        }
        self.revision = revision;
        Ok(self)
    }

    pub fn state(&self) -> ProviderProfileState {
        self.state
    }

    pub fn mark_ready_after_verified_connection(&mut self) -> Result<(), ProviderValueError> {
        if self.state != ProviderProfileState::AwaitingConnectionTest {
            return Err(ProviderValueError(
                "somente perfil pendente pode ficar pronto",
            ));
        }
        self.state = ProviderProfileState::Ready;
        Ok(())
    }

    pub fn require_connection_test(&mut self) {
        if self.state == ProviderProfileState::Ready {
            self.state = ProviderProfileState::AwaitingConnectionTest;
        }
    }

    /// Rebuilds editable metadata while preserving the immutable profile ID.
    /// Every edit returns to AwaitingConnectionTest, invalidating prior evidence.
    #[allow(clippy::too_many_arguments)]
    pub fn edited_awaiting_connection_test(
        &self,
        display_name: impl Into<String>,
        key: ProviderModelKey,
        endpoint: ProviderEndpoint,
        model_digest: Option<String>,
        secret_reference: Option<SecretReference>,
        request_timeout_seconds: u16,
    ) -> Result<Self, ProviderValueError> {
        if self.state == ProviderProfileState::Disabled {
            return Err(ProviderValueError("perfil desativado não pode ser editado"));
        }
        let next_revision = self
            .revision
            .checked_add(1)
            .ok_or(ProviderValueError("revisão de perfil excedida"))?;
        Self::new_awaiting_connection_test(
            self.id.clone(),
            display_name,
            key,
            endpoint,
            secret_reference,
            request_timeout_seconds,
        )?
        .with_model_digest(model_digest)?
        .with_persisted_revision(next_revision)
    }

    /// Disable an existing profile. Disabled profiles cannot be tested or edited.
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
    fn editing_profile_preserves_immutable_id_and_invalidates_ready_state() {
        let mut original = ProviderProfile::new_awaiting_connection_test(
            ProfileId::new("immutable-profile-id").unwrap(),
            "Original profile",
            valid_key(),
            ProviderEndpoint::parse("http://localhost:11434").unwrap(),
            None,
            30,
        )
        .unwrap()
        .with_model_digest(Some(format!("sha256:{}", "a".repeat(64))))
        .unwrap();
        original.mark_ready_after_verified_connection().unwrap();
        assert_eq!(original.revision(), 1);

        let edited = original
            .edited_awaiting_connection_test(
                "Renamed profile",
                valid_key(),
                ProviderEndpoint::parse("http://localhost:11434").unwrap(),
                Some(format!("sha256:{}", "a".repeat(64))),
                None,
                45,
            )
            .unwrap();

        assert_eq!(edited.id().as_str(), "immutable-profile-id");
        assert_eq!(edited.revision(), original.revision() + 1);
        assert_eq!(edited.display_name(), "Renamed profile");
        assert_eq!(edited.request_timeout_seconds(), 45);
        assert_eq!(edited.state(), ProviderProfileState::AwaitingConnectionTest);
    }

    #[test]
    fn disabled_profile_cannot_be_edited() {
        let mut profile = ProviderProfile::new_awaiting_connection_test(
            ProfileId::new("disabled-profile").unwrap(),
            "Disabled profile",
            valid_key(),
            ProviderEndpoint::parse("http://localhost:11434").unwrap(),
            None,
            30,
        )
        .unwrap();
        profile.disable();

        assert!(
            profile
                .edited_awaiting_connection_test(
                    "Renamed",
                    valid_key(),
                    ProviderEndpoint::parse("http://localhost:11434").unwrap(),
                    None,
                    None,
                    30,
                )
                .is_err()
        );
    }

    #[test]
    fn provider_endpoint_debug_redacts_host_and_path() {
        let endpoint =
            ProviderEndpoint::parse("https://private.example.com/v1/tenant-token-marker").unwrap();

        let rendered = format!("{endpoint:?}");

        assert_eq!(rendered, "ProviderEndpoint([redacted])");
        assert!(!rendered.contains("private.example.com"));
        assert!(!rendered.contains("tenant-token-marker"));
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
            assert!(
                ProviderEndpoint::parse(endpoint).is_err(),
                "accepted {endpoint}"
            );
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
    fn secret_reference_rejects_noncanonical_windows_target_names() {
        assert!(SecretReference::new("Capri/provider/token").is_err());
        assert!(SecretReference::new("capri/provider token").is_err());
        assert!(SecretReference::new("capri\\provider").is_err());
        assert!(SecretReference::new("capri/provider/token").is_ok());
    }

    #[test]
    fn descriptor_requires_a_real_iso_calendar_date() {
        for invalid_date in ["2026-99-99", "2026-02-29", "2026-2-01", "verified-01"] {
            assert!(
                ProviderModelDescriptor::new(
                    valid_key(),
                    "api-v1",
                    "https://docs.example.com/provider",
                    invalid_date,
                    AuthenticationRequirement::SecretReferenceRequired,
                    ModelCapabilities::unknown(),
                )
                .is_err(),
                "accepted invalid verification date {invalid_date}"
            );
        }

        assert!(
            ProviderModelDescriptor::new(
                valid_key(),
                "api-v1",
                "https://docs.example.com/provider",
                "2024-02-29",
                AuthenticationRequirement::SecretReferenceRequired,
                ModelCapabilities::unknown(),
            )
            .is_ok()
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
    fn model_digest_requires_a_canonical_sha256_value() {
        let descriptor = ProviderModelDescriptor::new(
            valid_key(),
            "ollama/0.13.0",
            "https://docs.ollama.com/api-reference/show-model-details.md",
            "2026-12-17",
            AuthenticationRequirement::None,
            ModelCapabilities::unknown(),
        )
        .unwrap();
        assert!(
            descriptor
                .clone()
                .with_model_digest(Some(format!("sha256:{}", "a".repeat(64))))
                .is_ok()
        );
        for invalid in ["sha256:short", "sha256:GGGG", "md5:0123"] {
            assert!(
                descriptor
                    .clone()
                    .with_model_digest(Some(invalid.to_owned()))
                    .is_err()
            );
        }
    }

    #[test]
    fn provider_profile_debug_redacts_secret_reference() {
        let reference_value = "capri/provider/local-ollama/default";
        let profile = ProviderProfile::new_awaiting_connection_test(
            ProfileId::new("profile-debug").unwrap(),
            "Debug profile",
            valid_key(),
            ProviderEndpoint::parse("https://private.example.com/v1/tenant-token-marker").unwrap(),
            Some(SecretReference::new(reference_value).unwrap()),
            30,
        )
        .unwrap();

        let rendered = format!("{profile:?}");
        assert!(!rendered.contains(reference_value));
        assert!(!rendered.contains("private.example.com"));
        assert!(!rendered.contains("tenant-token-marker"));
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
        assert_eq!(
            profile.state(),
            ProviderProfileState::AwaitingConnectionTest
        );
        assert!(
            ProviderProfile::new_awaiting_connection_test(
                ProfileId::new("bad-timeout").unwrap(),
                "Invalid timeout",
                valid_key(),
                ProviderEndpoint::parse("http://localhost:11434").unwrap(),
                None,
                0,
            )
            .is_err()
        );
    }
}
