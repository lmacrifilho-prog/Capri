//! Adaptador do Windows Credential Manager para segredos de providers.
//!
//! A persistência deve ser escolhida explicitamente na construção. Nenhuma
//! política padrão é aplicada. O acesso é serializado dentro do processo Capri.

use capri_application::provider_gateway::{ProviderSecretStore, SecretStoreFailure};
use capri_domain::SecretReference;
use keyring_core::{CredentialStore, Entry, Error as KeyringError};
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex};
use zeroize::Zeroizing;

const SERVICE_NAME: &str = "Capri.Provider.Secret";
const USER_NAME: &str = "capri";
const MAX_CREDENTIAL_BLOB_BYTES: usize = 5 * 512;

static CREDENTIAL_ACCESS_LOCK: Mutex<()> = Mutex::new(());

/// Escopo de persistência. A ausência de Default força uma escolha explícita.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CredentialPersistence {
    Session,
    LocalMachine,
    Enterprise,
}

impl CredentialPersistence {
    const fn keyring_value(self) -> &'static str {
        match self {
            Self::Session => "Session",
            Self::LocalMachine => "Local",
            Self::Enterprise => "Enterprise",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsSecretStoreInitError;

impl fmt::Display for WindowsSecretStoreInitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Windows Credential Manager não pôde ser inicializado")
    }
}

impl std::error::Error for WindowsSecretStoreInitError {}

pub struct WindowsSecretStore {
    store: Arc<CredentialStore>,
    persistence: CredentialPersistence,
}

impl fmt::Debug for WindowsSecretStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WindowsSecretStore")
            .field("persistence", &self.persistence)
            .finish_non_exhaustive()
    }
}

impl WindowsSecretStore {
    /// Inicializa o backend com escopo explícito e sem store global/default.
    pub fn new(persistence: CredentialPersistence) -> Result<Self, WindowsSecretStoreInitError> {
        let store: Arc<CredentialStore> =
            windows_native_keyring_store::Store::new().map_err(|_| WindowsSecretStoreInitError)?;
        Ok(Self { store, persistence })
    }

    /// Creates the store for provider credentials under the approved policy.
    ///
    /// LocalMachine persists across later logon sessions for the same user on
    /// this computer. The current unauthenticated Ollama runtime does not wire
    /// this store; a future authenticated provider must opt into composition.
    pub fn for_provider_credentials() -> Result<Self, WindowsSecretStoreInitError> {
        Self::new(CredentialPersistence::LocalMachine)
    }

    fn entry(&self, reference: &SecretReference) -> Result<Entry, SecretStoreFailure> {
        let target = format!("{SERVICE_NAME}.{}", reference.as_store_key());
        let modifiers = HashMap::from([
            ("persistence", self.persistence.keyring_value()),
            ("target", target.as_str()),
        ]);

        Entry::new_in_store_with_modifiers(&self.store, SERVICE_NAME, USER_NAME, &modifiers)
            .map_err(map_keyring_error)
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'static, ()>, SecretStoreFailure> {
        CREDENTIAL_ACCESS_LOCK
            .lock()
            .map_err(|_| SecretStoreFailure::Unavailable)
    }
}

impl ProviderSecretStore for WindowsSecretStore {
    fn contains(&self, reference: &SecretReference) -> Result<bool, SecretStoreFailure> {
        let _guard = self.lock()?;
        let entry = self.entry(reference)?;

        match entry.get_secret() {
            Ok(secret) => {
                let _secret = Zeroizing::new(secret);
                Ok(true)
            }
            Err(KeyringError::NoEntry) => Ok(false),
            Err(error) => Err(map_keyring_error(error)),
        }
    }

    fn store(&self, reference: &SecretReference, secret: &[u8]) -> Result<(), SecretStoreFailure> {
        if secret.is_empty() || secret.len() > MAX_CREDENTIAL_BLOB_BYTES {
            return Err(SecretStoreFailure::InvalidSecretLength);
        }

        let _guard = self.lock()?;
        self.entry(reference)?
            .set_secret(secret)
            .map_err(map_keyring_error)
    }

    fn with_secret<R, F>(
        &self,
        reference: &SecretReference,
        consume: F,
    ) -> Result<R, SecretStoreFailure>
    where
        F: FnOnce(&[u8]) -> R,
    {
        // Serialize only the Credential Manager call. Do not hold the global
        // store lock while the consumer performs provider/network I/O.
        let secret = {
            let _guard = self.lock()?;
            let entry = self.entry(reference)?;
            Zeroizing::new(entry.get_secret().map_err(map_keyring_error)?)
        };
        Ok(consume(secret.as_slice()))
    }

    fn delete(&self, reference: &SecretReference) -> Result<(), SecretStoreFailure> {
        let _guard = self.lock()?;
        match self.entry(reference)?.delete_credential() {
            Ok(()) | Err(KeyringError::NoEntry) => Ok(()),
            Err(error) => Err(map_keyring_error(error)),
        }
    }
}

fn map_keyring_error(error: KeyringError) -> SecretStoreFailure {
    match error {
        KeyringError::NoEntry => SecretStoreFailure::NotFound,
        KeyringError::NoStorageAccess(_) => SecretStoreFailure::AccessDenied,
        KeyringError::TooLong(_, _) => SecretStoreFailure::InvalidSecretLength,
        KeyringError::PlatformFailure(_) => SecretStoreFailure::Unavailable,
        _ => SecretStoreFailure::CorruptEntry,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persistence_mapping_is_explicit_and_has_no_implicit_default() {
        assert_eq!(CredentialPersistence::Session.keyring_value(), "Session");
        assert_eq!(CredentialPersistence::LocalMachine.keyring_value(), "Local");
        assert_eq!(
            CredentialPersistence::Enterprise.keyring_value(),
            "Enterprise"
        );
    }

    #[test]
    fn approved_provider_credential_factory_uses_local_machine_persistence() {
        let store = WindowsSecretStore::for_provider_credentials()
            .expect("Windows Credential Manager should initialize in CI");
        assert_eq!(store.persistence, CredentialPersistence::LocalMachine);
        assert_eq!(store.persistence.keyring_value(), "Local");
    }

    #[test]
    fn credential_size_limit_is_2560_bytes() {
        assert_eq!(MAX_CREDENTIAL_BLOB_BYTES, 2560);
    }

    #[test]
    fn windows_credential_manager_round_trips_and_deletes_ephemeral_secret() {
        // Session is deliberately limited to this disposable synthetic CI fixture.
        // DEC-014 approves LocalMachine as the provider-credential policy.
        let store = WindowsSecretStore::new(CredentialPersistence::Session)
            .expect("Windows Credential Manager should initialize in the CI runner");
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock should be after the Unix epoch")
            .as_nanos();
        let reference =
            SecretReference::new(format!("capri/test/ci-{}-{nonce}", std::process::id()))
                .expect("test reference should be valid");
        let synthetic_secret = b"capri-ephemeral-ci-secret";

        store
            .delete(&reference)
            .expect("pre-test cleanup should be idempotent");
        assert_eq!(store.contains(&reference), Ok(false));

        let round_trip = (|| {
            store.store(&reference, synthetic_secret)?;
            if !store.contains(&reference)? {
                return Err(SecretStoreFailure::Unavailable);
            }
            store.with_secret(&reference, |value| value == synthetic_secret)
        })();

        // Always attempt cleanup before asserting the round-trip result.
        let cleanup = store.delete(&reference);
        assert!(cleanup.is_ok(), "ephemeral credential cleanup must succeed");
        assert_eq!(round_trip, Ok(true));
        assert_eq!(store.contains(&reference), Ok(false));
    }

    struct EphemeralCredentialCleanup<'a> {
        store: &'a WindowsSecretStore,
        reference: &'a SecretReference,
        database_path: &'a std::path::Path,
    }

    impl Drop for EphemeralCredentialCleanup<'_> {
        fn drop(&mut self) {
            let _ = self.store.delete(self.reference);
            let _ = std::fs::remove_file(self.database_path);
        }
    }

    #[test]
    fn credential_material_is_used_from_the_vault_but_never_persisted_or_debugged() {
        use crate::sqlite_provider_profile_repository::SqliteProviderProfileRepository;
        use capri_application::provider_gateway::ProviderProfileRepository;
        use capri_domain::{
            ModelId, ProfileId, ProviderEndpoint, ProviderId, ProviderModelKey, ProviderProfile,
        };

        let store = WindowsSecretStore::for_provider_credentials()
            .expect("Windows Credential Manager LocalMachine store should initialize in CI");
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock should be after the Unix epoch")
            .as_nanos();
        let reference =
            SecretReference::new(format!("capri/test/audit-{}-{nonce}", std::process::id()))
                .expect("synthetic secret reference should be valid");
        let synthetic_secret = b"capri-synthetic-secret-material-not-for-sqlite";
        let database_path = std::env::temp_dir().join(format!(
            "capri-secret-audit-{}-{nonce}.sqlite3",
            std::process::id()
        ));

        let _cleanup = EphemeralCredentialCleanup {
            store: &store,
            reference: &reference,
            database_path: &database_path,
        };
        store
            .delete(&reference)
            .expect("pre-test cleanup should be idempotent");
        store
            .store(&reference, synthetic_secret)
            .expect("synthetic secret should be stored only in Credential Manager");

        // A fresh store instance represents a new application/runtime instance.
        let reopened_store = WindowsSecretStore::for_provider_credentials()
            .expect("a second LocalMachine store instance should initialize");
        assert_eq!(
            reopened_store.persistence,
            CredentialPersistence::LocalMachine
        );

        let profile = ProviderProfile::new_awaiting_connection_test(
            ProfileId::new("credential-audit-profile").unwrap(),
            "Credential audit",
            ProviderModelKey::new(
                ProviderId::new("example-provider").unwrap(),
                ModelId::new("example-model-v1").unwrap(),
            ),
            ProviderEndpoint::parse("http://localhost:11434").unwrap(),
            Some(reference.clone()),
            30,
        )
        .expect("profile should hold only the opaque secret reference");

        {
            let mut repository = SqliteProviderProfileRepository::open(&database_path)
                .expect("temporary SQLite database should open");
            repository
                .save_awaiting_connection_test(&profile)
                .expect("profile metadata should persist");
        }

        let database_bytes =
            std::fs::read(&database_path).expect("closed SQLite database should be readable");
        assert!(
            !database_bytes
                .windows(synthetic_secret.len())
                .any(|window| window == synthetic_secret),
            "credential bytes must never appear in the SQLite database"
        );

        let vault_round_trip = reopened_store
            .with_secret(&reference, |value| value == synthetic_secret)
            .expect("secret should be read from Credential Manager");
        assert!(
            vault_round_trip,
            "the real vault should return the synthetic secret"
        );

        let persisted = {
            let repository = SqliteProviderProfileRepository::open(&database_path)
                .expect("SQLite database should reopen");
            repository
                .find_by_id(profile.id())
                .expect("persisted profile should be readable")
                .expect("persisted profile should exist")
        };
        assert_eq!(persisted.secret_reference(), Some(&reference));

        let presentation = capri_application::ProviderProfileSummary::from(persisted.clone());
        let presentation_debug = format!("{presentation:?}");
        let reference_value = reference.as_store_key();
        let secret_text = std::str::from_utf8(synthetic_secret).unwrap();
        assert!(!presentation_debug.contains(reference_value));
        assert!(!presentation_debug.contains(secret_text));
        assert!(!presentation_debug.contains("localhost:11434"));

        let profile_debug = format!("{persisted:?}");
        let store_debug = format!("{store:?}");
        let reopened_store_debug = format!("{reopened_store:?}");
        assert!(!profile_debug.contains(reference_value));
        assert!(!profile_debug.contains(secret_text));
        assert!(!profile_debug.contains("localhost:11434"));
        assert!(!store_debug.contains(reference_value));
        assert!(!store_debug.contains(secret_text));
        assert!(!reopened_store_debug.contains(reference_value));
        assert!(!reopened_store_debug.contains(secret_text));
        assert!(profile_debug.contains("redacted"));

        let cleanup = store.delete(&reference);
        let database_cleanup = std::fs::remove_file(&database_path);
        assert!(
            cleanup.is_ok(),
            "synthetic Credential Manager entry must be deleted"
        );
        assert!(
            database_cleanup.is_ok(),
            "temporary SQLite database must be deleted"
        );
    }
}
