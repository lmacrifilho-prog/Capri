//! Repositório SQLite local para perfis de providers.
//!
//! O caller abre o arquivo SQLite no LocalAppData do usuário e entrega a conexão
//! pronta. Este módulo não escolhe diretórios, política de backup ou persistência
//! de credenciais. Somente SecretReference é armazenada; bytes de credenciais
//! pertencem exclusivamente ao ProviderSecretStore.
//!
//! O acesso é síncrono. A composição deve executar operações de repositório fora
//! da thread de renderização GPUI. O adapter não altera journal_mode: essa decisão
//! pertence à composição do banco compartilhado e à política de storage aprovada.

use capri_application::provider_connection::{
    PersistedConnectionEvidence, ProviderConnectionEvidence,
};
use capri_application::provider_gateway::{ProviderProfileRepository, RepositoryFailure};
use capri_domain::{
    CapabilityStatus, ModelCapabilities, ModelId, ProfileId, ProviderEndpoint, ProviderId,
    ProviderModelKey, ProviderProfile, ProviderProfileState, SecretReference,
};
use rusqlite::{Connection, OptionalExtension, Row, params};
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

const SCHEMA_VERSION: i64 = 4;
const SCHEMA_V1_CHECKSUM: &str = "595f4e0503958d0939a8139d455f34d09395c82c4fa1e32c99a0d23b137aeec7";
const MIGRATION_V2_SQL: &str = "ALTER TABLE provider_profiles ADD COLUMN model_digest TEXT;";
const MIGRATION_V2_CHECKSUM: &str =
    "aab9ad5bb46ab65de66294e5f2aaea1ac22dd1f6f9589efc902339a137d7cda7";
const MIGRATION_V3_SQL: &str = "
CREATE TABLE provider_profiles_v3 (
    profile_id TEXT NOT NULL PRIMARY KEY,
    display_name TEXT NOT NULL,
    provider_id TEXT NOT NULL,
    model_id TEXT NOT NULL,
    endpoint TEXT NOT NULL,
    secret_reference TEXT,
    model_digest TEXT,
    request_timeout_seconds INTEGER NOT NULL
        CHECK (request_timeout_seconds BETWEEN 1 AND 600),
    state TEXT NOT NULL
        CHECK (state IN ('awaiting_connection_test', 'ready', 'disabled'))
);
INSERT INTO provider_profiles_v3 (
    profile_id, display_name, provider_id, model_id, endpoint, secret_reference,
    model_digest, request_timeout_seconds, state
)
SELECT
    profile_id, display_name, provider_id, model_id, endpoint, secret_reference,
    model_digest, request_timeout_seconds, state
FROM provider_profiles;
DROP TABLE provider_profiles;
ALTER TABLE provider_profiles_v3 RENAME TO provider_profiles;
CREATE TABLE provider_connection_evidence (
    profile_id TEXT NOT NULL PRIMARY KEY,
    provider_id TEXT NOT NULL,
    model_id TEXT NOT NULL,
    endpoint TEXT NOT NULL,
    api_revision TEXT NOT NULL,
    model_digest TEXT NOT NULL,
    streaming TEXT NOT NULL,
    tool_calling TEXT NOT NULL,
    structured_output TEXT NOT NULL,
    multimodal_input TEXT NOT NULL,
    multimodal_output TEXT NOT NULL,
    cancellation TEXT NOT NULL,
    checked_at_unix_ms INTEGER NOT NULL
);
";
const MIGRATION_V3_CHECKSUM: &str =
    "526abe48093a9807635812380a95c740f00b6dc9b5c12830da01e6f54465abf9";
const MIGRATION_V4_SQL: &str = "ALTER TABLE provider_profiles ADD COLUMN profile_revision INTEGER NOT NULL DEFAULT 1 CHECK (profile_revision >= 1);
ALTER TABLE provider_connection_evidence ADD COLUMN profile_revision INTEGER NOT NULL DEFAULT 1 CHECK (profile_revision >= 1);";
const MIGRATION_V4_CHECKSUM: &str =
    "162ace0dae4aa57f4b2c15e98473ed082fb2f99092a8f76ba1a2022377bdcd72";
const MIGRATIONS_TABLE_SQL: &str = "
CREATE TABLE IF NOT EXISTS capri_provider_profile_migrations (
    version INTEGER NOT NULL PRIMARY KEY,
    checksum TEXT NOT NULL
);";
const PROFILES_TABLE_SQL: &str = "
CREATE TABLE IF NOT EXISTS provider_profiles (
    profile_id TEXT NOT NULL PRIMARY KEY,
    display_name TEXT NOT NULL,
    provider_id TEXT NOT NULL,
    model_id TEXT NOT NULL,
    endpoint TEXT NOT NULL,
    secret_reference TEXT,
    request_timeout_seconds INTEGER NOT NULL
        CHECK (request_timeout_seconds BETWEEN 1 AND 600),
    state TEXT NOT NULL
        CHECK (state IN ('awaiting_connection_test', 'disabled'))
);
";

const SELECT_PROFILE_COLUMNS: &str = "
profile_id, display_name, provider_id, model_id, endpoint,
secret_reference, model_digest, request_timeout_seconds, state, profile_revision";

#[derive(Debug)]
pub struct SqliteProviderProfileRepository {
    connection: Connection,
}

#[derive(Debug)]
struct StoredProfile {
    profile_id: String,
    display_name: String,
    provider_id: String,
    model_id: String,
    endpoint: String,
    secret_reference: Option<String>,
    model_digest: Option<String>,
    request_timeout_seconds: i64,
    state: String,
    profile_revision: i64,
}

impl SqliteProviderProfileRepository {
    /// Abre um banco existente ou cria um novo arquivo no path informado.
    ///
    /// O chamador é responsável por resolver um caminho canônico dentro do
    /// LocalAppData privado do usuário, aplicar as ACLs aprovadas e nunca usar
    /// ProgramData, diretório do executável ou network share.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, RepositoryFailure> {
        let connection = Connection::open(path).map_err(|_| RepositoryFailure::Unavailable)?;
        Self::new(connection)
    }

    /// Constrói o adapter sobre uma conexão SQLite já aberta.
    ///
    /// Foreign keys ficam habilitadas nesta conexão e o busy timeout é limitado
    /// a cinco segundos. A aplicação deve manter um writer lógico serializado.
    pub fn new(connection: Connection) -> Result<Self, RepositoryFailure> {
        connection
            .busy_timeout(Duration::from_secs(5))
            .map_err(|_| RepositoryFailure::Unavailable)?;
        connection
            .pragma_update(None, "foreign_keys", true)
            .map_err(|_| RepositoryFailure::Unavailable)?;

        let mut repository = Self { connection };
        repository.initialize_schema()?;
        Ok(repository)
    }

    fn initialize_schema(&mut self) -> Result<(), RepositoryFailure> {
        let transaction = self
            .connection
            .transaction()
            .map_err(|_| RepositoryFailure::Unavailable)?;

        transaction
            .execute_batch(MIGRATIONS_TABLE_SQL)
            .map_err(|_| RepositoryFailure::WriteFailed)?;

        let current_version: i64 = transaction
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM capri_provider_profile_migrations",
                [],
                |row| row.get(0),
            )
            .map_err(|_| RepositoryFailure::CorruptData)?;
        let profile_table_exists: bool = transaction
            .query_row(
                "SELECT EXISTS(
                    SELECT 1 FROM sqlite_master
                    WHERE type = 'table' AND name = 'provider_profiles'
                )",
                [],
                |row| row.get(0),
            )
            .map_err(|_| RepositoryFailure::CorruptData)?;

        match current_version {
            0 => {
                if profile_table_exists {
                    return Err(RepositoryFailure::CorruptData);
                }
                transaction
                    .execute_batch(PROFILES_TABLE_SQL)
                    .map_err(|_| RepositoryFailure::WriteFailed)?;
                transaction
                    .execute(
                        "INSERT INTO capri_provider_profile_migrations (version, checksum) VALUES (1, ?1)",
                        [SCHEMA_V1_CHECKSUM],
                    )
                    .map_err(|_| RepositoryFailure::WriteFailed)?;
                transaction
                    .execute_batch(MIGRATION_V2_SQL)
                    .map_err(|_| RepositoryFailure::WriteFailed)?;
                transaction
                    .execute(
                        "INSERT INTO capri_provider_profile_migrations (version, checksum) VALUES (2, ?1)",
                        [MIGRATION_V2_CHECKSUM],
                    )
                    .map_err(|_| RepositoryFailure::WriteFailed)?;
                transaction
                    .execute_batch(MIGRATION_V3_SQL)
                    .map_err(|_| RepositoryFailure::WriteFailed)?;
                transaction
                    .execute(
                        "INSERT INTO capri_provider_profile_migrations (version, checksum) VALUES (3, ?1)",
                        [MIGRATION_V3_CHECKSUM],
                    )
                    .map_err(|_| RepositoryFailure::WriteFailed)?;
                transaction
                    .execute_batch(MIGRATION_V4_SQL)
                    .map_err(|_| RepositoryFailure::WriteFailed)?;
                transaction
                    .execute(
                        "INSERT INTO capri_provider_profile_migrations (version, checksum) VALUES (4, ?1)",
                        [MIGRATION_V4_CHECKSUM],
                    )
                    .map_err(|_| RepositoryFailure::WriteFailed)?;
            }
            1 => {
                let checksum: String = transaction
                    .query_row(
                        "SELECT checksum FROM capri_provider_profile_migrations WHERE version = 1",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| RepositoryFailure::CorruptData)?;
                if checksum != SCHEMA_V1_CHECKSUM || !profile_table_exists {
                    return Err(RepositoryFailure::CorruptData);
                }
                transaction
                    .execute_batch(MIGRATION_V2_SQL)
                    .map_err(|_| RepositoryFailure::WriteFailed)?;
                transaction
                    .execute(
                        "INSERT INTO capri_provider_profile_migrations (version, checksum) VALUES (2, ?1)",
                        [MIGRATION_V2_CHECKSUM],
                    )
                    .map_err(|_| RepositoryFailure::WriteFailed)?;
                transaction
                    .execute_batch(MIGRATION_V3_SQL)
                    .map_err(|_| RepositoryFailure::WriteFailed)?;
                transaction
                    .execute(
                        "INSERT INTO capri_provider_profile_migrations (version, checksum) VALUES (3, ?1)",
                        [MIGRATION_V3_CHECKSUM],
                    )
                    .map_err(|_| RepositoryFailure::WriteFailed)?;
                transaction
                    .execute_batch(MIGRATION_V4_SQL)
                    .map_err(|_| RepositoryFailure::WriteFailed)?;
                transaction
                    .execute(
                        "INSERT INTO capri_provider_profile_migrations (version, checksum) VALUES (4, ?1)",
                        [MIGRATION_V4_CHECKSUM],
                    )
                    .map_err(|_| RepositoryFailure::WriteFailed)?;
            }
            2 => {
                let checksum_v1: String = transaction
                    .query_row(
                        "SELECT checksum FROM capri_provider_profile_migrations WHERE version = 1",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| RepositoryFailure::CorruptData)?;
                let checksum_v2: String = transaction
                    .query_row(
                        "SELECT checksum FROM capri_provider_profile_migrations WHERE version = 2",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| RepositoryFailure::CorruptData)?;
                if checksum_v1 != SCHEMA_V1_CHECKSUM
                    || checksum_v2 != MIGRATION_V2_CHECKSUM
                    || !profile_table_exists
                {
                    return Err(RepositoryFailure::CorruptData);
                }
                transaction
                    .execute_batch(MIGRATION_V3_SQL)
                    .map_err(|_| RepositoryFailure::WriteFailed)?;
                transaction
                    .execute(
                        "INSERT INTO capri_provider_profile_migrations (version, checksum) VALUES (3, ?1)",
                        [MIGRATION_V3_CHECKSUM],
                    )
                    .map_err(|_| RepositoryFailure::WriteFailed)?;
                transaction
                    .execute_batch(MIGRATION_V4_SQL)
                    .map_err(|_| RepositoryFailure::WriteFailed)?;
                transaction
                    .execute(
                        "INSERT INTO capri_provider_profile_migrations (version, checksum) VALUES (4, ?1)",
                        [MIGRATION_V4_CHECKSUM],
                    )
                    .map_err(|_| RepositoryFailure::WriteFailed)?;
            }
            3 => {
                for (version, expected) in [
                    (1_i64, SCHEMA_V1_CHECKSUM),
                    (2_i64, MIGRATION_V2_CHECKSUM),
                    (3_i64, MIGRATION_V3_CHECKSUM),
                ] {
                    let actual: String = transaction
                        .query_row(
                            "SELECT checksum FROM capri_provider_profile_migrations WHERE version = ?1",
                            [version],
                            |row| row.get(0),
                        )
                        .map_err(|_| RepositoryFailure::CorruptData)?;
                    if actual != expected {
                        return Err(RepositoryFailure::CorruptData);
                    }
                }
                if !profile_table_exists {
                    return Err(RepositoryFailure::CorruptData);
                }
                transaction
                    .execute_batch(MIGRATION_V4_SQL)
                    .map_err(|_| RepositoryFailure::WriteFailed)?;
                transaction
                    .execute(
                        "INSERT INTO capri_provider_profile_migrations (version, checksum) VALUES (4, ?1)",
                        [MIGRATION_V4_CHECKSUM],
                    )
                    .map_err(|_| RepositoryFailure::WriteFailed)?;
            }
            SCHEMA_VERSION => {
                for (version, expected) in [
                    (1_i64, SCHEMA_V1_CHECKSUM),
                    (2_i64, MIGRATION_V2_CHECKSUM),
                    (3_i64, MIGRATION_V3_CHECKSUM),
                    (4_i64, MIGRATION_V4_CHECKSUM),
                ] {
                    let actual: String = transaction.query_row(
                        "SELECT checksum FROM capri_provider_profile_migrations WHERE version = ?1",
                        [version],
                        |row| row.get(0),
                    )
                    .map_err(|_| RepositoryFailure::CorruptData)?;
                    if actual != expected {
                        return Err(RepositoryFailure::CorruptData);
                    }
                }
                if !profile_table_exists {
                    return Err(RepositoryFailure::CorruptData);
                }
                transaction.query_row(
                    "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'provider_connection_evidence'",
                    [], |_| Ok(())
                ).map_err(|_| RepositoryFailure::CorruptData)?;
            }
            _ => return Err(RepositoryFailure::CorruptData),
        }

        transaction
            .commit()
            .map_err(|_| RepositoryFailure::WriteFailed)
    }

    fn load_profile(
        &self,
        profile_id: &ProfileId,
    ) -> Result<Option<ProviderProfile>, RepositoryFailure> {
        let sql =
            format!("SELECT {SELECT_PROFILE_COLUMNS} FROM provider_profiles WHERE profile_id = ?1");
        let stored = self
            .connection
            .query_row(&sql, [profile_id.as_str()], read_stored_profile)
            .optional()
            .map_err(|_| RepositoryFailure::ReadFailed)?;

        let Some(stored) = stored else {
            return Ok(None);
        };
        let profile = decode_stored_profile(stored)?;
        if profile.state() == ProviderProfileState::Ready {
            let evidence = self
                .connection_evidence(profile_id)?
                .ok_or(RepositoryFailure::CorruptData)?;
            if evidence.key() != profile.key()
                || evidence.endpoint() != profile.endpoint()
                || evidence.model_digest() != profile.model_digest()
                || evidence.profile_revision() != profile.revision()
            {
                return Err(RepositoryFailure::CorruptData);
            }
        }
        Ok(Some(profile))
    }
}

impl ProviderProfileRepository for SqliteProviderProfileRepository {
    fn save_awaiting_connection_test(
        &mut self,
        profile: &ProviderProfile,
    ) -> Result<(), RepositoryFailure> {
        if profile.state() != ProviderProfileState::AwaitingConnectionTest
            || profile.revision() != 1
        {
            return Err(RepositoryFailure::InvalidState);
        }

        let transaction = self
            .connection
            .transaction()
            .map_err(|_| RepositoryFailure::Unavailable)?;
        let secret_reference = profile
            .secret_reference()
            .map(SecretReference::as_store_key);

        transaction
            .execute(
                "INSERT INTO provider_profiles (
                    profile_id, display_name, provider_id, model_id, endpoint,
                    secret_reference, model_digest, request_timeout_seconds, state, profile_revision
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'awaiting_connection_test', ?9)",
                params![
                    profile.id().as_str(),
                    profile.display_name(),
                    profile.key().provider_id().as_str(),
                    profile.key().model_id().as_str(),
                    profile.endpoint().as_str(),
                    secret_reference,
                    profile.model_digest(),
                    i64::from(profile.request_timeout_seconds()),
                    i64::try_from(profile.revision())
                        .map_err(|_| RepositoryFailure::InvalidState)?
                ],
            )
            .map_err(map_write_error)?;

        transaction
            .commit()
            .map_err(|_| RepositoryFailure::WriteFailed)
    }

    fn find_by_id(
        &self,
        profile_id: &ProfileId,
    ) -> Result<Option<ProviderProfile>, RepositoryFailure> {
        self.load_profile(profile_id)
    }

    fn update_awaiting_connection_test(
        &mut self,
        profile: &ProviderProfile,
    ) -> Result<bool, RepositoryFailure> {
        if profile.state() != ProviderProfileState::AwaitingConnectionTest {
            return Err(RepositoryFailure::InvalidState);
        }
        let transaction = self
            .connection
            .transaction()
            .map_err(|_| RepositoryFailure::Unavailable)?;
        let secret_reference = profile
            .secret_reference()
            .map(SecretReference::as_store_key);
        let changed = transaction
            .execute(
                "UPDATE provider_profiles
             SET display_name = ?2, provider_id = ?3, model_id = ?4, endpoint = ?5,
                 secret_reference = ?6, model_digest = ?7, request_timeout_seconds = ?8,
                 state = 'awaiting_connection_test', profile_revision = ?9
             WHERE profile_id = ?1 AND state != 'disabled' AND profile_revision + 1 = ?9",
                params![
                    profile.id().as_str(),
                    profile.display_name(),
                    profile.key().provider_id().as_str(),
                    profile.key().model_id().as_str(),
                    profile.endpoint().as_str(),
                    secret_reference,
                    profile.model_digest(),
                    i64::from(profile.request_timeout_seconds()),
                    i64::try_from(profile.revision())
                        .map_err(|_| RepositoryFailure::InvalidState)?
                ],
            )
            .map_err(map_write_error)?;
        if changed == 1 {
            transaction
                .execute(
                    "DELETE FROM provider_connection_evidence WHERE profile_id = ?1",
                    [profile.id().as_str()],
                )
                .map_err(|_| RepositoryFailure::WriteFailed)?;
        }
        transaction
            .commit()
            .map_err(|_| RepositoryFailure::WriteFailed)?;
        Ok(changed == 1)
    }

    fn persist_connection_evidence_and_mark_ready(
        &mut self,
        profile_id: &ProfileId,
        evidence: &ProviderConnectionEvidence,
    ) -> Result<bool, RepositoryFailure> {
        if evidence.profile_id() != profile_id
            || evidence.model_digest().is_none_or(|digest| {
                let Some(hash) = digest.strip_prefix("sha256:") else {
                    return true;
                };
                hash.len() != 64
                    || !hash
                        .bytes()
                        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
            })
            || evidence.api_revision().is_empty()
        {
            return Err(RepositoryFailure::InvalidState);
        }
        let transaction = self
            .connection
            .transaction()
            .map_err(|_| RepositoryFailure::Unavailable)?;
        let current = transaction
            .query_row(
                "SELECT profile_id, display_name, provider_id, model_id, endpoint,
                    secret_reference, model_digest, request_timeout_seconds, state, profile_revision
             FROM provider_profiles WHERE profile_id = ?1",
                [profile_id.as_str()],
                read_stored_profile,
            )
            .optional()
            .map_err(|_| RepositoryFailure::ReadFailed)?;
        let Some(stored) = current else {
            transaction
                .rollback()
                .map_err(|_| RepositoryFailure::WriteFailed)?;
            return Ok(false);
        };
        let profile = decode_stored_profile(stored)?;
        if profile.state() != ProviderProfileState::AwaitingConnectionTest
            || profile.key() != evidence.key()
            || profile.endpoint() != evidence.endpoint()
            || profile.model_digest() != evidence.model_digest()
            || profile.revision() != evidence.profile_revision()
        {
            transaction
                .rollback()
                .map_err(|_| RepositoryFailure::WriteFailed)?;
            return Ok(false);
        }
        let checked_at_ms = evidence
            .checked_at()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| RepositoryFailure::InvalidState)?
            .as_millis();
        let checked_at_ms =
            i64::try_from(checked_at_ms).map_err(|_| RepositoryFailure::InvalidState)?;
        let caps = evidence.capabilities();
        transaction
            .execute(
                "INSERT OR REPLACE INTO provider_connection_evidence (
                profile_id, provider_id, model_id, endpoint, api_revision, model_digest,
                streaming, tool_calling, structured_output, multimodal_input,
                multimodal_output, cancellation, checked_at_unix_ms, profile_revision
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
                params![
                    profile_id.as_str(),
                    evidence.key().provider_id().as_str(),
                    evidence.key().model_id().as_str(),
                    evidence.endpoint().as_str(),
                    evidence.api_revision(),
                    evidence.model_digest(),
                    capability_status_str(caps.streaming),
                    capability_status_str(caps.tool_calling),
                    capability_status_str(caps.structured_output),
                    capability_status_str(caps.multimodal_input),
                    capability_status_str(caps.multimodal_output),
                    capability_status_str(caps.cancellation),
                    checked_at_ms,
                    i64::try_from(evidence.profile_revision())
                        .map_err(|_| RepositoryFailure::InvalidState)?
                ],
            )
            .map_err(map_write_error)?;
        let changed = transaction
            .execute(
                "UPDATE provider_profiles SET state = 'ready'
             WHERE profile_id = ?1 AND state = 'awaiting_connection_test'",
                [profile_id.as_str()],
            )
            .map_err(map_write_error)?;
        if changed != 1 {
            transaction
                .rollback()
                .map_err(|_| RepositoryFailure::WriteFailed)?;
            return Ok(false);
        }
        transaction
            .commit()
            .map_err(|_| RepositoryFailure::WriteFailed)?;
        Ok(true)
    }

    fn connection_evidence(
        &self,
        profile_id: &ProfileId,
    ) -> Result<Option<PersistedConnectionEvidence>, RepositoryFailure> {
        let row = self
            .connection
            .query_row(
                "SELECT e.provider_id, e.model_id, e.endpoint, e.api_revision,
                    e.model_digest, e.streaming, e.tool_calling, e.structured_output,
                    e.multimodal_input, e.multimodal_output, e.cancellation,
                    e.checked_at_unix_ms, p.profile_id, p.provider_id, p.model_id,
                    p.endpoint, p.model_digest, p.state, e.profile_revision, p.profile_revision
             FROM provider_connection_evidence e
             JOIN provider_profiles p ON p.profile_id = e.profile_id
             WHERE e.profile_id = ?1 AND p.state = 'ready'",
                [profile_id.as_str()],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, String>(4)?,
                        row.get::<_, String>(5)?,
                        row.get::<_, String>(6)?,
                        row.get::<_, String>(7)?,
                        row.get::<_, String>(8)?,
                        row.get::<_, String>(9)?,
                        row.get::<_, String>(10)?,
                        row.get::<_, i64>(11)?,
                        row.get::<_, String>(12)?,
                        row.get::<_, String>(13)?,
                        row.get::<_, String>(14)?,
                        row.get::<_, String>(15)?,
                        row.get::<_, Option<String>>(16)?,
                        row.get::<_, String>(17)?,
                        row.get::<_, i64>(18)?,
                        row.get::<_, i64>(19)?,
                    ))
                },
            )
            .optional()
            .map_err(|_| RepositoryFailure::ReadFailed)?;
        let Some((
            e_provider,
            e_model,
            e_endpoint,
            api_revision,
            digest,
            streaming,
            tool_calling,
            structured_output,
            multimodal_input,
            multimodal_output,
            cancellation,
            checked_at_ms,
            stored_profile_id,
            p_provider,
            p_model,
            p_endpoint,
            p_digest,
            p_state,
            evidence_revision,
            profile_revision,
        )) = row
        else {
            return Ok(None);
        };
        if stored_profile_id != profile_id.as_str()
            || p_state != "ready"
            || e_provider != p_provider
            || e_model != p_model
            || e_endpoint != p_endpoint
            || p_digest.as_deref() != Some(digest.as_str())
            || evidence_revision != profile_revision
        {
            return Err(RepositoryFailure::CorruptData);
        }
        if !digest.starts_with("sha256:") {
            return Err(RepositoryFailure::CorruptData);
        }
        let provider_id =
            ProviderId::new(e_provider).map_err(|_| RepositoryFailure::CorruptData)?;
        let model_id = ModelId::new(e_model).map_err(|_| RepositoryFailure::CorruptData)?;
        let endpoint =
            ProviderEndpoint::parse(e_endpoint).map_err(|_| RepositoryFailure::CorruptData)?;
        let key = ProviderModelKey::new(provider_id, model_id);
        let millis = u64::try_from(checked_at_ms).map_err(|_| RepositoryFailure::CorruptData)?;
        let checked_at = UNIX_EPOCH + Duration::from_millis(millis);
        let evidence = PersistedConnectionEvidence::from_store(
            profile_id.clone(),
            u64::try_from(profile_revision).map_err(|_| RepositoryFailure::CorruptData)?,
            key,
            endpoint,
            api_revision,
            digest,
            ModelCapabilities {
                streaming: parse_capability_status(&streaming)?,
                tool_calling: parse_capability_status(&tool_calling)?,
                structured_output: parse_capability_status(&structured_output)?,
                multimodal_input: parse_capability_status(&multimodal_input)?,
                multimodal_output: parse_capability_status(&multimodal_output)?,
                cancellation: parse_capability_status(&cancellation)?,
            },
            checked_at,
        );
        Ok(Some(evidence))
    }

    fn list_profiles(&self) -> Result<Vec<ProviderProfile>, RepositoryFailure> {
        let sql = format!(
            "SELECT {SELECT_PROFILE_COLUMNS}
             FROM provider_profiles
             ORDER BY profile_id COLLATE BINARY"
        );
        let mut profiles = Vec::new();
        let mut statement = self
            .connection
            .prepare(&sql)
            .map_err(|_| RepositoryFailure::ReadFailed)?;
        let rows = statement
            .query_map([], read_stored_profile)
            .map_err(|_| RepositoryFailure::ReadFailed)?;
        for row in rows {
            let stored = row.map_err(|_| RepositoryFailure::ReadFailed)?;
            profiles.push(decode_stored_profile(stored)?);
        }
        drop(statement);
        for profile in &profiles {
            if profile.state() == ProviderProfileState::Ready {
                let evidence = self
                    .connection_evidence(profile.id())?
                    .ok_or(RepositoryFailure::CorruptData)?;
                if evidence.key() != profile.key()
                    || evidence.endpoint() != profile.endpoint()
                    || evidence.model_digest() != profile.model_digest()
                    || evidence.profile_revision() != profile.revision()
                {
                    return Err(RepositoryFailure::CorruptData);
                }
            }
        }
        Ok(profiles)
    }

    fn set_disabled(&mut self, profile_id: &ProfileId) -> Result<bool, RepositoryFailure> {
        let changed = self
            .connection
            .execute(
                "UPDATE provider_profiles
             SET state = 'disabled'
             WHERE profile_id = ?1 AND state IN ('awaiting_connection_test', 'ready')",
                [profile_id.as_str()],
            )
            .map_err(map_write_error)?;
        Ok(changed == 1)
    }

    fn delete(&mut self, profile_id: &ProfileId) -> Result<bool, RepositoryFailure> {
        let transaction = self
            .connection
            .transaction()
            .map_err(|_| RepositoryFailure::Unavailable)?;
        transaction
            .execute(
                "DELETE FROM provider_connection_evidence WHERE profile_id = ?1",
                [profile_id.as_str()],
            )
            .map_err(map_write_error)?;
        let changed = transaction
            .execute(
                "DELETE FROM provider_profiles WHERE profile_id = ?1",
                [profile_id.as_str()],
            )
            .map_err(map_write_error)?;
        transaction
            .commit()
            .map_err(|_| RepositoryFailure::WriteFailed)?;
        Ok(changed == 1)
    }
}

fn parse_capability_status(value: &str) -> Result<CapabilityStatus, RepositoryFailure> {
    match value {
        "unknown" => Ok(CapabilityStatus::Unknown),
        "supported" => Ok(CapabilityStatus::Supported),
        "unsupported" => Ok(CapabilityStatus::Unsupported),
        _ => Err(RepositoryFailure::CorruptData),
    }
}

fn capability_status_str(status: CapabilityStatus) -> &'static str {
    match status {
        CapabilityStatus::Unknown => "unknown",
        CapabilityStatus::Supported => "supported",
        CapabilityStatus::Unsupported => "unsupported",
    }
}

fn read_stored_profile(row: &Row<'_>) -> rusqlite::Result<StoredProfile> {
    Ok(StoredProfile {
        profile_id: row.get(0)?,
        display_name: row.get(1)?,
        provider_id: row.get(2)?,
        model_id: row.get(3)?,
        endpoint: row.get(4)?,
        secret_reference: row.get(5)?,
        model_digest: row.get(6)?,
        request_timeout_seconds: row.get(7)?,
        state: row.get(8)?,
        profile_revision: row.get(9)?,
    })
}

fn decode_stored_profile(stored: StoredProfile) -> Result<ProviderProfile, RepositoryFailure> {
    let id = ProfileId::new(stored.profile_id).map_err(|_| RepositoryFailure::CorruptData)?;
    let provider_id =
        ProviderId::new(stored.provider_id).map_err(|_| RepositoryFailure::CorruptData)?;
    let model_id = ModelId::new(stored.model_id).map_err(|_| RepositoryFailure::CorruptData)?;
    let key = ProviderModelKey::new(provider_id, model_id);
    let endpoint =
        ProviderEndpoint::parse(stored.endpoint).map_err(|_| RepositoryFailure::CorruptData)?;
    let secret_reference = stored
        .secret_reference
        .map(SecretReference::new)
        .transpose()
        .map_err(|_| RepositoryFailure::CorruptData)?;
    let timeout = u16::try_from(stored.request_timeout_seconds)
        .map_err(|_| RepositoryFailure::CorruptData)?;

    let mut profile = ProviderProfile::new_awaiting_connection_test(
        id,
        stored.display_name,
        key,
        endpoint,
        secret_reference,
        timeout,
    )
    .map_err(|_| RepositoryFailure::CorruptData)?
    .with_model_digest(stored.model_digest)
    .map_err(|_| RepositoryFailure::CorruptData)?
    .with_persisted_revision(
        u64::try_from(stored.profile_revision).map_err(|_| RepositoryFailure::CorruptData)?,
    )
    .map_err(|_| RepositoryFailure::CorruptData)?;

    match stored.state.as_str() {
        "awaiting_connection_test" => {}
        "disabled" => profile.disable(),
        "ready" => {
            profile
                .mark_ready_after_verified_connection()
                .map_err(|_| RepositoryFailure::CorruptData)?;
        }
        _ => return Err(RepositoryFailure::CorruptData),
    }
    Ok(profile)
}

fn map_write_error(error: rusqlite::Error) -> RepositoryFailure {
    match error.sqlite_error_code() {
        Some(rusqlite::ffi::ErrorCode::ConstraintViolation) => RepositoryFailure::Conflict,
        _ => RepositoryFailure::WriteFailed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use capri_application::provider_connection::{
        ProviderCancellation, ProviderConnectionAdapter, ProviderConnectionTestService,
    };
    use capri_application::provider_gateway::{
        AdapterValidation, ProviderConfigurationAdapter, ProviderFailure, ProviderProfileDraft,
        ProviderSecretStore, ProviderSetupError, ProviderSetupService, SecretStoreFailure,
    };
    use capri_domain::{
        AuthenticationRequirement, ModelCapabilities, ModelId, ProviderModelDescriptor,
        SupportedModelCatalog,
    };
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Instant, SystemTime, UNIX_EPOCH};

    fn sample_profile(id: &str) -> ProviderProfile {
        ProviderProfile::new_awaiting_connection_test(
            ProfileId::new(id).unwrap(),
            format!("Profile {id}"),
            ProviderModelKey::new(
                ProviderId::new("example-provider").unwrap(),
                ModelId::new("example-model-v1").unwrap(),
            ),
            ProviderEndpoint::parse("https://api.example.com/v1").unwrap(),
            Some(SecretReference::new("capri/provider/example/default").unwrap()),
            45,
        )
        .unwrap()
        .with_model_digest(Some(format!("sha256:{}", "c".repeat(64))))
        .unwrap()
    }

    struct FakeConnectionAdapter {
        provider_id: ProviderId,
        validation: AdapterValidation,
    }

    impl ProviderConnectionAdapter for FakeConnectionAdapter {
        fn provider_id(&self) -> &ProviderId {
            &self.provider_id
        }

        fn check_connection(
            &self,
            _endpoint: &ProviderEndpoint,
            _model_id: &str,
            _secret: Option<&[u8]>,
            _deadline: Instant,
            _cancellation: &ProviderCancellation,
        ) -> Result<AdapterValidation, ProviderFailure> {
            Ok(self.validation.clone())
        }
    }

    struct FakeSecretStore;

    impl ProviderSecretStore for FakeSecretStore {
        fn contains(&self, _reference: &SecretReference) -> Result<bool, SecretStoreFailure> {
            Ok(true)
        }

        fn store(
            &self,
            _reference: &SecretReference,
            _secret: &[u8],
        ) -> Result<(), SecretStoreFailure> {
            Ok(())
        }

        fn with_secret<R, F>(
            &self,
            _reference: &SecretReference,
            consume: F,
        ) -> Result<R, SecretStoreFailure>
        where
            F: FnOnce(&[u8]) -> R,
        {
            Ok(consume(b"test-only-secret"))
        }

        fn delete(&self, _reference: &SecretReference) -> Result<(), SecretStoreFailure> {
            Ok(())
        }
    }

    fn verified_evidence(profile: &ProviderProfile) -> ProviderConnectionEvidence {
        let digest = profile.model_digest().unwrap().to_owned();
        let capabilities = ModelCapabilities {
            streaming: CapabilityStatus::Supported,
            tool_calling: CapabilityStatus::Unsupported,
            structured_output: CapabilityStatus::Unknown,
            multimodal_input: CapabilityStatus::Supported,
            multimodal_output: CapabilityStatus::Unsupported,
            cancellation: CapabilityStatus::Unknown,
        };
        let descriptor = ProviderModelDescriptor::new(
            profile.key().clone(),
            "api-v1",
            "https://docs.example.com/provider",
            "2026-12-17",
            AuthenticationRequirement::SecretReferenceRequired,
            capabilities,
        )
        .unwrap()
        .with_model_digest(Some(digest.clone()))
        .unwrap();
        let mut catalog = SupportedModelCatalog::default();
        catalog.insert(descriptor).unwrap();
        let adapter = FakeConnectionAdapter {
            provider_id: profile.key().provider_id().clone(),
            validation: AdapterValidation {
                api_revision: "api-v1".to_owned(),
                model_digest: Some(digest),
                capabilities,
            },
        };
        ProviderConnectionTestService::new(&catalog, &adapter, &FakeSecretStore)
            .test_connection(profile, &ProviderCancellation::new())
            .unwrap()
    }

    #[test]
    fn schema_v1_database_migrates_existing_profiles_without_inventing_a_digest() {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch(MIGRATIONS_TABLE_SQL).unwrap();
        connection.execute_batch(PROFILES_TABLE_SQL).unwrap();
        connection
            .execute(
                "INSERT INTO capri_provider_profile_migrations (version, checksum)
                 VALUES (1, ?1)",
                [SCHEMA_V1_CHECKSUM],
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO provider_profiles (
                    profile_id, display_name, provider_id, model_id, endpoint,
                    secret_reference, request_timeout_seconds, state
                 ) VALUES (?1, ?2, ?3, ?4, ?5, NULL, ?6, 'awaiting_connection_test')",
                params![
                    "legacy-profile",
                    "Legacy profile",
                    "ollama",
                    "qwen3.5:2b",
                    "http://localhost:11434",
                    45
                ],
            )
            .unwrap();

        let repository = SqliteProviderProfileRepository::new(connection).unwrap();
        let profile_id = ProfileId::new("legacy-profile").unwrap();
        let profile = repository
            .find_by_id(&profile_id)
            .unwrap()
            .expect("legacy profile must survive migration");
        let version: i64 = repository
            .connection
            .query_row(
                "SELECT MAX(version) FROM capri_provider_profile_migrations",
                [],
                |row| row.get(0),
            )
            .unwrap();

        assert_eq!(version, 4);
        assert!(
            repository.connection.query_row(
                "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'provider_connection_evidence'",
                [],
                |_| Ok(())
            ).is_ok()
        );
        assert_eq!(profile.display_name(), "Legacy profile");
        assert_eq!(profile.model_digest(), None);
        assert_eq!(profile.revision(), 1);
        assert_eq!(
            profile.state(),
            ProviderProfileState::AwaitingConnectionTest
        );
    }

    #[test]
    fn file_database_round_trips_profile_after_reopening_connection() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after the Unix epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "capri-provider-profiles-{}-{nonce}.sqlite3",
            std::process::id()
        ));

        let profile = sample_profile("persistent-profile");
        let evidence = verified_evidence(&profile);
        {
            let mut repository =
                SqliteProviderProfileRepository::open(&path).expect("repository should open");
            repository
                .save_awaiting_connection_test(&profile)
                .expect("profile should be committed");
            assert!(
                repository
                    .persist_connection_evidence_and_mark_ready(profile.id(), &evidence)
                    .unwrap()
            );
        }

        {
            let repository =
                SqliteProviderProfileRepository::open(&path).expect("database should reopen");
            let ready = repository.find_by_id(profile.id()).unwrap().unwrap();
            assert_eq!(ready.state(), ProviderProfileState::Ready);
            let persisted = repository
                .connection_evidence(profile.id())
                .unwrap()
                .unwrap();
            assert_eq!(persisted.model_digest(), evidence.model_digest());
            assert_eq!(persisted.profile_revision(), evidence.profile_revision());
            assert_eq!(persisted.key(), evidence.key());
            assert_eq!(persisted.endpoint(), evidence.endpoint());
            assert_eq!(persisted.capabilities(), evidence.capabilities());
            assert_eq!(repository.list_profiles().unwrap(), vec![ready]);
        }

        std::fs::remove_file(&path).expect("test database should be removed");
    }

    #[test]
    fn successful_connection_evidence_survives_reopen_and_edit_invalidates_it() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock should be after Unix epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "capri-provider-evidence-{}-{nonce}.sqlite3",
            std::process::id()
        ));
        let profile = sample_profile("evidence-profile");
        let evidence = verified_evidence(&profile);
        {
            let mut repository = SqliteProviderProfileRepository::open(&path).unwrap();
            repository.save_awaiting_connection_test(&profile).unwrap();
            assert!(
                repository
                    .persist_connection_evidence_and_mark_ready(profile.id(), &evidence)
                    .unwrap()
            );
            let ready = repository.find_by_id(profile.id()).unwrap().unwrap();
            assert_eq!(ready.state(), ProviderProfileState::Ready);
            let persisted = repository
                .connection_evidence(profile.id())
                .unwrap()
                .unwrap();
            assert_eq!(
                persisted.model_digest(),
                Some(evidence.model_digest().unwrap())
            );
            assert_eq!(persisted.profile_revision(), evidence.profile_revision());
            assert_eq!(persisted.key(), evidence.key());
            assert_eq!(persisted.endpoint(), evidence.endpoint());
            assert_eq!(persisted.capabilities(), evidence.capabilities());
        }
        {
            let mut repository = SqliteProviderProfileRepository::open(&path).unwrap();
            let ready = repository.find_by_id(profile.id()).unwrap().unwrap();
            assert_eq!(ready.state(), ProviderProfileState::Ready);
            let persisted = repository
                .connection_evidence(profile.id())
                .unwrap()
                .unwrap();
            assert_eq!(
                persisted.model_digest(),
                Some(evidence.model_digest().unwrap())
            );
            assert_eq!(persisted.profile_revision(), evidence.profile_revision());
            assert_eq!(persisted.key(), evidence.key());
            assert_eq!(persisted.endpoint(), evidence.endpoint());
            assert_eq!(persisted.capabilities(), evidence.capabilities());

            let edited = ready
                .edited_awaiting_connection_test(
                    "Edited display name",
                    ready.key().clone(),
                    ready.endpoint().clone(),
                    ready.model_digest().map(str::to_owned),
                    ready.secret_reference().cloned(),
                    90,
                )
                .unwrap();
            assert!(repository.update_awaiting_connection_test(&edited).unwrap());
            assert!(
                !repository
                    .persist_connection_evidence_and_mark_ready(profile.id(), &evidence)
                    .unwrap()
            );
            let pending = repository.find_by_id(profile.id()).unwrap().unwrap();
            assert_eq!(pending.id(), profile.id());
            assert_eq!(pending.revision(), ready.revision() + 1);
            assert_eq!(pending.display_name(), "Edited display name");
            assert_eq!(
                pending.state(),
                ProviderProfileState::AwaitingConnectionTest
            );
            assert!(
                repository
                    .connection_evidence(profile.id())
                    .unwrap()
                    .is_none()
            );
        }
        std::fs::remove_file(&path).expect("test database should be removed");
    }

    #[test]
    fn duplicate_profile_id_is_a_conflict_and_does_not_overwrite_existing_profile() {
        let connection = Connection::open_in_memory().unwrap();
        let mut repository = SqliteProviderProfileRepository::new(connection).unwrap();
        let original = sample_profile("duplicate-profile");
        repository.save_awaiting_connection_test(&original).unwrap();

        let replacement = ProviderProfile::new_awaiting_connection_test(
            original.id().clone(),
            "Different name",
            original.key().clone(),
            original.endpoint().clone(),
            original.secret_reference().cloned(),
            90,
        )
        .unwrap();

        assert_eq!(
            repository.save_awaiting_connection_test(&replacement),
            Err(RepositoryFailure::Conflict)
        );
        assert_eq!(
            repository.find_by_id(original.id()).unwrap(),
            Some(original)
        );
    }

    #[test]
    fn disabled_profile_round_trips_and_can_be_deleted_without_secret_side_effects() {
        let connection = Connection::open_in_memory().unwrap();
        let mut repository = SqliteProviderProfileRepository::new(connection).unwrap();
        let profile = sample_profile("disabled-profile");
        repository.save_awaiting_connection_test(&profile).unwrap();

        assert!(repository.set_disabled(profile.id()).unwrap());
        let mut expected_disabled = profile.clone();
        expected_disabled.disable();
        assert_eq!(
            repository.find_by_id(profile.id()).unwrap(),
            Some(expected_disabled)
        );
        assert!(
            repository
                .connection_evidence(profile.id())
                .unwrap()
                .is_none()
        );

        assert!(repository.delete(profile.id()).unwrap());
        assert!(!repository.delete(profile.id()).unwrap());
        assert_eq!(repository.find_by_id(profile.id()).unwrap(), None);
    }

    #[test]
    fn disabled_or_ready_profile_cannot_be_inserted_as_pending() {
        let connection = Connection::open_in_memory().unwrap();
        let mut repository = SqliteProviderProfileRepository::new(connection).unwrap();
        let mut disabled = sample_profile("disabled-insert");
        disabled.disable();

        assert_eq!(
            repository.save_awaiting_connection_test(&disabled),
            Err(RepositoryFailure::InvalidState)
        );
    }

    #[test]
    fn persisted_invalid_secret_reference_fails_closed() {
        let connection = Connection::open_in_memory().unwrap();
        let mut repository = SqliteProviderProfileRepository::new(connection).unwrap();
        let profile = sample_profile("corrupt-reference");
        repository.save_awaiting_connection_test(&profile).unwrap();

        repository
            .connection
            .execute(
                "UPDATE provider_profiles SET secret_reference = 'INVALID' WHERE profile_id = ?1",
                [profile.id().as_str()],
            )
            .unwrap();

        assert_eq!(
            repository.find_by_id(profile.id()),
            Err(RepositoryFailure::CorruptData)
        );
    }

    struct StaticProviderAdapter {
        provider_id: ProviderId,
        calls: AtomicUsize,
    }

    impl ProviderConfigurationAdapter for StaticProviderAdapter {
        fn provider_id(&self) -> &ProviderId {
            &self.provider_id
        }

        fn validate_configuration(
            &self,
            _endpoint: &ProviderEndpoint,
            _model_id: &str,
            _timeout: Duration,
        ) -> Result<AdapterValidation, ProviderFailure> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            Ok(AdapterValidation {
                api_revision: "api-v1".to_owned(),
                capabilities: ModelCapabilities::unknown(),
                model_digest: None,
            })
        }
    }

    struct NoSecretStore;

    impl ProviderSecretStore for NoSecretStore {
        fn contains(&self, _reference: &SecretReference) -> Result<bool, SecretStoreFailure> {
            Ok(false)
        }

        fn store(
            &self,
            _reference: &SecretReference,
            _secret: &[u8],
        ) -> Result<(), SecretStoreFailure> {
            Err(SecretStoreFailure::Unavailable)
        }

        fn with_secret<R, F>(
            &self,
            _reference: &SecretReference,
            _consume: F,
        ) -> Result<R, SecretStoreFailure>
        where
            F: FnOnce(&[u8]) -> R,
        {
            Err(SecretStoreFailure::Unavailable)
        }

        fn delete(&self, _reference: &SecretReference) -> Result<(), SecretStoreFailure> {
            Ok(())
        }
    }

    #[test]
    fn setup_service_does_not_persist_invalid_configuration_and_saves_valid_profile_pending() {
        let connection = Connection::open_in_memory().unwrap();
        let mut repository = SqliteProviderProfileRepository::new(connection).unwrap();
        let provider_id = ProviderId::new("example-provider").unwrap();
        let model_id = ModelId::new("example-model-v1").unwrap();
        let key = ProviderModelKey::new(provider_id.clone(), model_id);
        let descriptor = ProviderModelDescriptor::new(
            key.clone(),
            "api-v1",
            "https://docs.example.com/provider",
            "2026-12-16",
            AuthenticationRequirement::None,
            ModelCapabilities::unknown(),
        )
        .unwrap();
        let mut catalog = SupportedModelCatalog::default();
        catalog.insert(descriptor).unwrap();
        let adapter = StaticProviderAdapter {
            provider_id,
            calls: AtomicUsize::new(0),
        };
        let secrets = NoSecretStore;

        let invalid_draft = ProviderProfileDraft {
            id: ProfileId::new("invalid-profile").unwrap(),
            display_name: "Invalid timeout".to_owned(),
            key: key.clone(),
            model_digest: None,
            endpoint: ProviderEndpoint::parse("https://api.example.com/v1").unwrap(),
            secret_reference: None,
            request_timeout_seconds: 0,
        };
        let invalid_result = {
            let mut service =
                ProviderSetupService::new(&catalog, &adapter, &secrets, &mut repository);
            service.configure(invalid_draft)
        };

        assert_eq!(
            invalid_result,
            Err(ProviderSetupError::InvalidConfiguration)
        );
        assert!(repository.list_profiles().unwrap().is_empty());
        assert_eq!(adapter.calls.load(Ordering::SeqCst), 0);

        let valid_draft = ProviderProfileDraft {
            id: ProfileId::new("valid-profile").unwrap(),
            display_name: "Valid provider".to_owned(),
            key,
            model_digest: None,
            endpoint: ProviderEndpoint::parse("https://api.example.com/v1").unwrap(),
            secret_reference: None,
            request_timeout_seconds: 30,
        };
        let saved = {
            let mut service =
                ProviderSetupService::new(&catalog, &adapter, &secrets, &mut repository);
            service.configure(valid_draft).unwrap()
        };

        assert_eq!(saved.state(), ProviderProfileState::AwaitingConnectionTest);
        assert_eq!(repository.list_profiles().unwrap(), vec![saved]);
        assert_eq!(adapter.calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn invalid_configuration_does_not_overwrite_existing_profile_after_reopen() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock should be after Unix epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "capri-invalid-config-{}-{nonce}.sqlite3",
            std::process::id()
        ));

        let original = sample_profile("persistent-profile");
        {
            let mut repository = SqliteProviderProfileRepository::open(&path).unwrap();
            repository.save_awaiting_connection_test(&original).unwrap();
        }

        let provider_id = ProviderId::new("example-provider").unwrap();
        let model_id = ModelId::new("example-model-v1").unwrap();
        let key = ProviderModelKey::new(provider_id.clone(), model_id);
        let descriptor = ProviderModelDescriptor::new(
            key.clone(),
            "api-v1",
            "https://docs.example.com/provider",
            "2026-12-17",
            AuthenticationRequirement::None,
            ModelCapabilities::unknown(),
        )
        .unwrap();
        let mut catalog = SupportedModelCatalog::default();
        catalog.insert(descriptor).unwrap();
        let adapter = StaticProviderAdapter {
            provider_id,
            calls: AtomicUsize::new(0),
        };
        let secrets = NoSecretStore;
        let invalid_draft = ProviderProfileDraft {
            id: original.id().clone(),
            display_name: "Invalid replacement".to_owned(),
            key,
            model_digest: None,
            endpoint: ProviderEndpoint::parse("https://api.example.com/v1").unwrap(),
            secret_reference: None,
            request_timeout_seconds: 0,
        };

        {
            let mut repository = SqliteProviderProfileRepository::open(&path).unwrap();
            let result = {
                let mut service =
                    ProviderSetupService::new(&catalog, &adapter, &secrets, &mut repository);
                service.configure(invalid_draft)
            };
            assert_eq!(result, Err(ProviderSetupError::InvalidConfiguration));
            assert_eq!(repository.list_profiles().unwrap(), vec![original.clone()]);
            assert_eq!(adapter.calls.load(Ordering::SeqCst), 0);
        }

        {
            let repository = SqliteProviderProfileRepository::open(&path).unwrap();
            assert_eq!(
                repository.find_by_id(original.id()).unwrap(),
                Some(original)
            );
            assert_eq!(repository.list_profiles().unwrap().len(), 1);
        }

        std::fs::remove_file(&path).expect("temporary SQLite database should be removed");
    }

}
