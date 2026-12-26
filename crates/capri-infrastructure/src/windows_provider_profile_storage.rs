//! Composição segura do armazenamento local de perfis de providers no Windows.
//!
//! A pasta Capri é criada com DACL protegida desde o primeiro instante. Pastas
//! existentes não são reparadas: são auditadas e recusadas se não forem privadas.
//! O SQLite armazena apenas SecretReference opaca; este módulo não compõe o cofre.

use crate::sqlite_agent_run_store::SqliteAgentRunDefinitionStore;
use crate::sqlite_conversation_repository::SqliteConversationRepository;
use crate::sqlite_mcp_server_registry::SqliteMcpServerRegistryStore;
use crate::sqlite_mcp_tool_catalog::SqliteMcpToolCatalogStore;
use crate::sqlite_provider_profile_repository::SqliteProviderProfileRepository;
use crate::sqlite_skill_catalog_store::SqliteSkillCatalogStore;
use crate::sqlite_task_audit_sink::SqliteTaskAuditSink;
use crate::sqlite_task_checkpoint_store::SqliteTaskCheckpointStore;
use crate::sqlite_tool_audit_sink::SqliteToolAuditSink;
use capri_application::conversation::ConversationRepository;
use capri_application::mcp_servers::McpServerRegistryStore;
use capri_application::provider_gateway::ProviderProfileRepository;
use capri_application::skills::SkillCatalogStore;
use seaworthy_fsguard::acl::{DIRECTORY_WRITE_RIGHTS, WriterPolicy};
use seaworthy_fsguard::windows::{
    SecurityDescriptor, audit_directory, create_directory, process_user,
};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const APPLICATION_DIRECTORY: &str = "Capri";
const DATABASE_FILE: &str = "provider-profiles.sqlite3";
const CONVERSATION_DATABASE_FILE: &str = "conversation-history.sqlite3";
const TOOL_AUDIT_DATABASE_FILE: &str = "tool-audit.sqlite3";
const SKILL_CATALOG_DATABASE_FILE: &str = "skill-catalog.sqlite3";
const TASK_AUDIT_DATABASE_FILE: &str = "task-audit.sqlite3";
const TASK_CHECKPOINT_DATABASE_FILE: &str = "task-checkpoints.sqlite3";
const AGENT_RUN_DEFINITIONS_DATABASE_FILE: &str = "agent-run-definitions.sqlite3";
const MCP_SERVER_REGISTRY_DATABASE_FILE: &str = "mcp-server-registry.sqlite3";
const MCP_TOOL_CATALOG_DATABASE_FILE: &str = "mcp-tool-catalog.sqlite3";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderProfileStorageError {
    LocalAppDataUnavailable,
    ProcessIdentityUnavailable,
    InvalidApplicationPath,
    DirectoryCreationFailed,
    DirectoryNotPrivate,
    DatabaseUnavailable,
    DatabaseCorrupt,
}

/// Resolves LocalAppData through the Windows Known Folders API and opens the
/// profile repository only after the application directory passes a full ACL audit.
pub fn open_default_repository()
-> Result<SqliteProviderProfileRepository, ProviderProfileStorageError> {
    let application_directory = win_desktop_utils::local_app_data(APPLICATION_DIRECTORY)
        .map_err(|_| ProviderProfileStorageError::LocalAppDataUnavailable)?;
    open_repository_in_directory(&application_directory)
}

/// The path is private to this module so production callers cannot select an
/// arbitrary storage root. Unit tests use isolated child folders under LocalAppData.
fn open_repository_in_directory(
    application_directory: &Path,
) -> Result<SqliteProviderProfileRepository, ProviderProfileStorageError> {
    if !application_directory.is_absolute()
        || application_directory
            .file_name()
            .and_then(|name| name.to_str())
            != Some(APPLICATION_DIRECTORY)
    {
        return Err(ProviderProfileStorageError::InvalidApplicationPath);
    }

    let user_sid = process_user()
        .map_err(|_| ProviderProfileStorageError::ProcessIdentityUnavailable)?
        .ok_or(ProviderProfileStorageError::ProcessIdentityUnavailable)?;
    ensure_private_application_directory(application_directory, &user_sid)?;

    let database_path = application_directory.join(DATABASE_FILE);
    let repository = SqliteProviderProfileRepository::open(&database_path)
        .map_err(|_| ProviderProfileStorageError::DatabaseUnavailable)?;

    repository
        .list_profiles()
        .map_err(|_| ProviderProfileStorageError::DatabaseCorrupt)?;

    // SQLite created or opened the database under the directory DACL. Re-audit
    // every object after opening, before exposing the repository to the runtime.
    audit_private_directory(application_directory, &user_sid)?;

    Ok(repository)
}

fn ensure_private_application_directory(
    application_directory: &Path,
    user_sid: &str,
) -> Result<(), ProviderProfileStorageError> {
    if !application_directory
        .parent()
        .is_some_and(|parent| parent.is_absolute() && parent.is_dir())
    {
        return Err(ProviderProfileStorageError::InvalidApplicationPath);
    }

    if !application_directory.exists() {
        let sddl =
            format!("O:{user_sid}D:P(A;OICI;FA;;;{user_sid})(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)");
        let descriptor = SecurityDescriptor::from_sddl(&sddl)
            .map_err(|_| ProviderProfileStorageError::DirectoryCreationFailed)?;

        // create_directory applies the protected descriptor atomically with
        // creation. A race or any failure is refused; it is never adopted.
        create_directory(application_directory, &descriptor)
            .map_err(|_| ProviderProfileStorageError::DirectoryCreationFailed)?;
    }

    audit_private_directory(application_directory, user_sid)
}

fn audit_private_directory(
    directory: &Path,
    user_sid: &str,
) -> Result<(), ProviderProfileStorageError> {
    let accounts = [user_sid];
    let policy = WriterPolicy::administrators(DIRECTORY_WRITE_RIGHTS)
        .with_accounts(&accounts, "current user");
    audit_directory(directory, &policy)
        .map_err(|_| ProviderProfileStorageError::DirectoryNotPrivate)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolAuditStorageError {
    LocalAppDataUnavailable,
    ProcessIdentityUnavailable,
    InvalidApplicationPath,
    DirectoryCreationFailed,
    DirectoryNotPrivate,
    DatabaseUnavailable,
}

/// Creates one ephemeral WebView2 user-data folder below Capri's audited private LocalAppData.
/// Existing folders are never repaired or adopted; creation and verification must both succeed.
pub fn create_default_browser_profile_session_directory()
-> Result<PathBuf, ProviderProfileStorageError> {
    static NEXT_SESSION: AtomicU64 = AtomicU64::new(1);

    let application_directory = win_desktop_utils::local_app_data(APPLICATION_DIRECTORY)
        .map_err(|_| ProviderProfileStorageError::LocalAppDataUnavailable)?;
    if !application_directory.is_absolute()
        || application_directory
            .file_name()
            .and_then(|name| name.to_str())
            != Some(APPLICATION_DIRECTORY)
    {
        return Err(ProviderProfileStorageError::InvalidApplicationPath);
    }

    let user_sid = process_user()
        .map_err(|_| ProviderProfileStorageError::ProcessIdentityUnavailable)?
        .ok_or(ProviderProfileStorageError::ProcessIdentityUnavailable)?;
    ensure_private_application_directory(&application_directory, &user_sid)?;

    let browser_root = application_directory.join("BrowserProfiles");
    ensure_private_application_directory(&browser_root, &user_sid)?;

    let unix_nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| ProviderProfileStorageError::DirectoryCreationFailed)?
        .as_nanos();
    let sequence = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
    let session_directory = browser_root.join(format!("Session-{unix_nanos}-{sequence}"));

    // The DACL is applied atomically on creation. A collision or an existing
    // attacker-controlled directory is refused rather than repaired.
    ensure_private_application_directory(&session_directory, &user_sid)?;
    audit_private_directory(&application_directory, &user_sid)?;
    audit_private_directory(&browser_root, &user_sid)?;
    audit_private_directory(&session_directory, &user_sid)?;

    Ok(session_directory)
}

/// Opens the tool audit database under the same protected LocalAppData directory
/// used by provider and conversation storage. No caller-selected path is accepted.
pub fn open_default_tool_audit_sink() -> Result<SqliteToolAuditSink, ToolAuditStorageError> {
    let application_directory = win_desktop_utils::local_app_data(APPLICATION_DIRECTORY)
        .map_err(|_| ToolAuditStorageError::LocalAppDataUnavailable)?;
    open_tool_audit_in_directory(&application_directory)
}

/// Kept private so production callers cannot redirect audit records to an arbitrary path.
fn open_tool_audit_in_directory(
    application_directory: &Path,
) -> Result<SqliteToolAuditSink, ToolAuditStorageError> {
    if !application_directory.is_absolute()
        || application_directory
            .file_name()
            .and_then(|name| name.to_str())
            != Some(APPLICATION_DIRECTORY)
    {
        return Err(ToolAuditStorageError::InvalidApplicationPath);
    }

    let user_sid = process_user()
        .map_err(|_| ToolAuditStorageError::ProcessIdentityUnavailable)?
        .ok_or(ToolAuditStorageError::ProcessIdentityUnavailable)?;
    ensure_private_application_directory(application_directory, &user_sid)
        .map_err(map_tool_audit_storage_error)?;

    let database_path = application_directory.join(TOOL_AUDIT_DATABASE_FILE);
    let sink = SqliteToolAuditSink::open(&database_path)
        .map_err(|_| ToolAuditStorageError::DatabaseUnavailable)?;

    audit_private_directory(application_directory, &user_sid)
        .map_err(map_tool_audit_storage_error)?;
    Ok(sink)
}

fn map_tool_audit_storage_error(error: ProviderProfileStorageError) -> ToolAuditStorageError {
    match error {
        ProviderProfileStorageError::LocalAppDataUnavailable => {
            ToolAuditStorageError::LocalAppDataUnavailable
        }
        ProviderProfileStorageError::ProcessIdentityUnavailable => {
            ToolAuditStorageError::ProcessIdentityUnavailable
        }
        ProviderProfileStorageError::InvalidApplicationPath => {
            ToolAuditStorageError::InvalidApplicationPath
        }
        ProviderProfileStorageError::DirectoryCreationFailed => {
            ToolAuditStorageError::DirectoryCreationFailed
        }
        ProviderProfileStorageError::DirectoryNotPrivate => {
            ToolAuditStorageError::DirectoryNotPrivate
        }
        ProviderProfileStorageError::DatabaseUnavailable
        | ProviderProfileStorageError::DatabaseCorrupt => {
            ToolAuditStorageError::DatabaseUnavailable
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillCatalogStorageError {
    LocalAppDataUnavailable,
    ProcessIdentityUnavailable,
    InvalidApplicationPath,
    DirectoryCreationFailed,
    DirectoryNotPrivate,
    DatabaseUnavailable,
    DatabaseCorrupt,
}

/// Opens the Skill package catalog under the same audited private LocalAppData
/// directory used by the other Capri databases. Caller-selected paths are refused.
pub fn open_default_skill_catalog_store()
-> Result<SqliteSkillCatalogStore, SkillCatalogStorageError> {
    let application_directory = win_desktop_utils::local_app_data(APPLICATION_DIRECTORY)
        .map_err(|_| SkillCatalogStorageError::LocalAppDataUnavailable)?;
    open_skill_catalog_store_in_directory(&application_directory)
}

fn open_skill_catalog_store_in_directory(
    application_directory: &Path,
) -> Result<SqliteSkillCatalogStore, SkillCatalogStorageError> {
    if !application_directory.is_absolute()
        || application_directory
            .file_name()
            .and_then(|name| name.to_str())
            != Some(APPLICATION_DIRECTORY)
    {
        return Err(SkillCatalogStorageError::InvalidApplicationPath);
    }
    let user_sid = process_user()
        .map_err(|_| SkillCatalogStorageError::ProcessIdentityUnavailable)?
        .ok_or(SkillCatalogStorageError::ProcessIdentityUnavailable)?;
    ensure_private_application_directory(application_directory, &user_sid)
        .map_err(map_skill_catalog_storage_error)?;

    let database_path = application_directory.join(SKILL_CATALOG_DATABASE_FILE);
    let store = SqliteSkillCatalogStore::open(&database_path)
        .map_err(|_| SkillCatalogStorageError::DatabaseUnavailable)?;
    store
        .load_packages()
        .map_err(|_| SkillCatalogStorageError::DatabaseCorrupt)?;
    audit_private_directory(application_directory, &user_sid)
        .map_err(map_skill_catalog_storage_error)?;
    Ok(store)
}

fn map_skill_catalog_storage_error(error: ProviderProfileStorageError) -> SkillCatalogStorageError {
    match error {
        ProviderProfileStorageError::LocalAppDataUnavailable => {
            SkillCatalogStorageError::LocalAppDataUnavailable
        }
        ProviderProfileStorageError::ProcessIdentityUnavailable => {
            SkillCatalogStorageError::ProcessIdentityUnavailable
        }
        ProviderProfileStorageError::InvalidApplicationPath => {
            SkillCatalogStorageError::InvalidApplicationPath
        }
        ProviderProfileStorageError::DirectoryCreationFailed => {
            SkillCatalogStorageError::DirectoryCreationFailed
        }
        ProviderProfileStorageError::DirectoryNotPrivate => {
            SkillCatalogStorageError::DirectoryNotPrivate
        }
        ProviderProfileStorageError::DatabaseUnavailable
        | ProviderProfileStorageError::DatabaseCorrupt => {
            SkillCatalogStorageError::DatabaseUnavailable
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrchestrationStorageError {
    LocalAppDataUnavailable,
    ProcessIdentityUnavailable,
    InvalidApplicationPath,
    DirectoryCreationFailed,
    DirectoryNotPrivate,
    DatabaseUnavailable,
    DatabaseCorrupt,
}

/// Opens the durable agent-run definition registry beside the task journal.
/// Objectives are stored only beneath the same current-user private ACL.
pub fn open_default_agent_run_definition_store()
-> Result<SqliteAgentRunDefinitionStore, OrchestrationStorageError> {
    let application_directory = win_desktop_utils::local_app_data(APPLICATION_DIRECTORY)
        .map_err(|_| OrchestrationStorageError::LocalAppDataUnavailable)?;
    if !application_directory.is_absolute()
        || application_directory
            .file_name()
            .and_then(|name| name.to_str())
            != Some(APPLICATION_DIRECTORY)
    {
        return Err(OrchestrationStorageError::InvalidApplicationPath);
    }
    let user_sid = process_user()
        .map_err(|_| OrchestrationStorageError::ProcessIdentityUnavailable)?
        .ok_or(OrchestrationStorageError::ProcessIdentityUnavailable)?;
    ensure_private_application_directory(&application_directory, &user_sid)
        .map_err(map_orchestration_storage_error)?;
    let store = SqliteAgentRunDefinitionStore::open(
        application_directory.join(AGENT_RUN_DEFINITIONS_DATABASE_FILE),
    )
    .map_err(|_| OrchestrationStorageError::DatabaseUnavailable)?;
    audit_private_directory(&application_directory, &user_sid)
        .map_err(map_orchestration_storage_error)?;
    Ok(store)
}

/// Opens the durable orchestration audit journal in the protected Capri directory.
/// The store is never exposed before the directory ACL is re-audited.
pub fn open_default_task_audit_sink() -> Result<SqliteTaskAuditSink, OrchestrationStorageError> {
    let application_directory = win_desktop_utils::local_app_data(APPLICATION_DIRECTORY)
        .map_err(|_| OrchestrationStorageError::LocalAppDataUnavailable)?;
    if !application_directory.is_absolute()
        || application_directory
            .file_name()
            .and_then(|name| name.to_str())
            != Some(APPLICATION_DIRECTORY)
    {
        return Err(OrchestrationStorageError::InvalidApplicationPath);
    }
    let user_sid = process_user()
        .map_err(|_| OrchestrationStorageError::ProcessIdentityUnavailable)?
        .ok_or(OrchestrationStorageError::ProcessIdentityUnavailable)?;
    ensure_private_application_directory(&application_directory, &user_sid)
        .map_err(map_orchestration_storage_error)?;
    let sink = SqliteTaskAuditSink::open(application_directory.join(TASK_AUDIT_DATABASE_FILE))
        .map_err(|_| OrchestrationStorageError::DatabaseUnavailable)?;
    audit_private_directory(&application_directory, &user_sid)
        .map_err(map_orchestration_storage_error)?;
    Ok(sink)
}

/// Opens the durable orchestration checkpoint store beside its audit journal.
/// Both stores use the same protected, current-user-only Capri directory.
pub fn open_default_task_checkpoint_store()
-> Result<SqliteTaskCheckpointStore, OrchestrationStorageError> {
    let application_directory = win_desktop_utils::local_app_data(APPLICATION_DIRECTORY)
        .map_err(|_| OrchestrationStorageError::LocalAppDataUnavailable)?;
    if !application_directory.is_absolute()
        || application_directory
            .file_name()
            .and_then(|name| name.to_str())
            != Some(APPLICATION_DIRECTORY)
    {
        return Err(OrchestrationStorageError::InvalidApplicationPath);
    }
    let user_sid = process_user()
        .map_err(|_| OrchestrationStorageError::ProcessIdentityUnavailable)?
        .ok_or(OrchestrationStorageError::ProcessIdentityUnavailable)?;
    ensure_private_application_directory(&application_directory, &user_sid)
        .map_err(map_orchestration_storage_error)?;
    let store =
        SqliteTaskCheckpointStore::open(application_directory.join(TASK_CHECKPOINT_DATABASE_FILE))
            .map_err(|_| OrchestrationStorageError::DatabaseUnavailable)?;
    audit_private_directory(&application_directory, &user_sid)
        .map_err(map_orchestration_storage_error)?;
    Ok(store)
}

fn map_orchestration_storage_error(
    error: ProviderProfileStorageError,
) -> OrchestrationStorageError {
    match error {
        ProviderProfileStorageError::LocalAppDataUnavailable => {
            OrchestrationStorageError::LocalAppDataUnavailable
        }
        ProviderProfileStorageError::ProcessIdentityUnavailable => {
            OrchestrationStorageError::ProcessIdentityUnavailable
        }
        ProviderProfileStorageError::InvalidApplicationPath => {
            OrchestrationStorageError::InvalidApplicationPath
        }
        ProviderProfileStorageError::DirectoryCreationFailed => {
            OrchestrationStorageError::DirectoryCreationFailed
        }
        ProviderProfileStorageError::DirectoryNotPrivate => {
            OrchestrationStorageError::DirectoryNotPrivate
        }
        ProviderProfileStorageError::DatabaseUnavailable
        | ProviderProfileStorageError::DatabaseCorrupt => {
            OrchestrationStorageError::DatabaseUnavailable
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversationStorageError {
    LocalAppDataUnavailable,
    ProcessIdentityUnavailable,
    InvalidApplicationPath,
    DirectoryCreationFailed,
    DirectoryNotPrivate,
    DatabaseUnavailable,
    DatabaseCorrupt,
}

/// Opens the local conversation database only after the shared application
/// directory passes the same protected-DACL audit as provider profiles.
pub fn open_default_conversation_repository()
-> Result<SqliteConversationRepository, ConversationStorageError> {
    let application_directory = win_desktop_utils::local_app_data(APPLICATION_DIRECTORY)
        .map_err(|_| ConversationStorageError::LocalAppDataUnavailable)?;
    if !application_directory.is_absolute()
        || application_directory
            .file_name()
            .and_then(|name| name.to_str())
            != Some(APPLICATION_DIRECTORY)
    {
        return Err(ConversationStorageError::InvalidApplicationPath);
    }

    let user_sid = process_user()
        .map_err(|_| ConversationStorageError::ProcessIdentityUnavailable)?
        .ok_or(ConversationStorageError::ProcessIdentityUnavailable)?;
    ensure_private_application_directory(&application_directory, &user_sid)
        .map_err(map_conversation_storage_error)?;

    let database_path = application_directory.join(CONVERSATION_DATABASE_FILE);
    let mut repository = SqliteConversationRepository::open(&database_path)
        .map_err(|_| ConversationStorageError::DatabaseUnavailable)?;
    let recovery_timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|duration| i64::try_from(duration.as_millis()).ok())
        .filter(|timestamp| *timestamp > 0)
        .ok_or(ConversationStorageError::DatabaseUnavailable)?;
    repository
        .recover_interrupted_messages(recovery_timestamp)
        .map_err(|_| ConversationStorageError::DatabaseCorrupt)?;
    repository
        .list_conversations()
        .map_err(|_| ConversationStorageError::DatabaseCorrupt)?;
    audit_private_directory(&application_directory, &user_sid)
        .map_err(map_conversation_storage_error)?;

    Ok(repository)
}

fn map_conversation_storage_error(error: ProviderProfileStorageError) -> ConversationStorageError {
    match error {
        ProviderProfileStorageError::LocalAppDataUnavailable => {
            ConversationStorageError::LocalAppDataUnavailable
        }
        ProviderProfileStorageError::ProcessIdentityUnavailable => {
            ConversationStorageError::ProcessIdentityUnavailable
        }
        ProviderProfileStorageError::InvalidApplicationPath => {
            ConversationStorageError::InvalidApplicationPath
        }
        ProviderProfileStorageError::DirectoryCreationFailed => {
            ConversationStorageError::DirectoryCreationFailed
        }
        ProviderProfileStorageError::DirectoryNotPrivate => {
            ConversationStorageError::DirectoryNotPrivate
        }
        ProviderProfileStorageError::DatabaseUnavailable => {
            ConversationStorageError::DatabaseUnavailable
        }
        ProviderProfileStorageError::DatabaseCorrupt => ConversationStorageError::DatabaseCorrupt,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpServerStorageError {
    LocalAppDataUnavailable,
    ProcessIdentityUnavailable,
    InvalidApplicationPath,
    DirectoryCreationFailed,
    DirectoryNotPrivate,
    DatabaseUnavailable,
    DatabaseCorrupt,
}

/// Opens only the local metadata registry under Capri's existing private ACL.
/// This adapter performs no DNS, network, OAuth or child-process operation.
pub fn open_default_mcp_server_registry()
-> Result<SqliteMcpServerRegistryStore, McpServerStorageError> {
    let application_directory = win_desktop_utils::local_app_data(APPLICATION_DIRECTORY)
        .map_err(|_| McpServerStorageError::LocalAppDataUnavailable)?;
    if !application_directory.is_absolute()
        || application_directory
            .file_name()
            .and_then(|name| name.to_str())
            != Some(APPLICATION_DIRECTORY)
    {
        return Err(McpServerStorageError::InvalidApplicationPath);
    }
    let user_sid = process_user()
        .map_err(|_| McpServerStorageError::ProcessIdentityUnavailable)?
        .ok_or(McpServerStorageError::ProcessIdentityUnavailable)?;
    ensure_private_application_directory(&application_directory, &user_sid)
        .map_err(map_mcp_server_storage_error)?;
    let store = SqliteMcpServerRegistryStore::open(
        application_directory.join(MCP_SERVER_REGISTRY_DATABASE_FILE),
    )
    .map_err(|_| McpServerStorageError::DatabaseUnavailable)?;
    store
        .list_servers()
        .map_err(|_| McpServerStorageError::DatabaseCorrupt)?;
    audit_private_directory(&application_directory, &user_sid)
        .map_err(map_mcp_server_storage_error)?;
    Ok(store)
}

/// Opens the persistent reviewed tool catalog under the same private Windows
/// application directory. No remote content is executed or granted by opening it.
pub fn open_default_mcp_tool_catalog_store()
-> Result<SqliteMcpToolCatalogStore, McpServerStorageError> {
    let application_directory = win_desktop_utils::local_app_data(APPLICATION_DIRECTORY)
        .map_err(|_| McpServerStorageError::LocalAppDataUnavailable)?;
    if !application_directory.is_absolute()
        || application_directory
            .file_name()
            .and_then(|name| name.to_str())
            != Some(APPLICATION_DIRECTORY)
    {
        return Err(McpServerStorageError::InvalidApplicationPath);
    }
    let user_sid = process_user()
        .map_err(|_| McpServerStorageError::ProcessIdentityUnavailable)?
        .ok_or(McpServerStorageError::ProcessIdentityUnavailable)?;
    ensure_private_application_directory(&application_directory, &user_sid)
        .map_err(map_mcp_server_storage_error)?;
    let store =
        SqliteMcpToolCatalogStore::open(application_directory.join(MCP_TOOL_CATALOG_DATABASE_FILE))
            .map_err(|_| McpServerStorageError::DatabaseUnavailable)?;
    audit_private_directory(&application_directory, &user_sid)
        .map_err(map_mcp_server_storage_error)?;
    Ok(store)
}

fn map_mcp_server_storage_error(error: ProviderProfileStorageError) -> McpServerStorageError {
    match error {
        ProviderProfileStorageError::LocalAppDataUnavailable => {
            McpServerStorageError::LocalAppDataUnavailable
        }
        ProviderProfileStorageError::ProcessIdentityUnavailable => {
            McpServerStorageError::ProcessIdentityUnavailable
        }
        ProviderProfileStorageError::InvalidApplicationPath => {
            McpServerStorageError::InvalidApplicationPath
        }
        ProviderProfileStorageError::DirectoryCreationFailed => {
            McpServerStorageError::DirectoryCreationFailed
        }
        ProviderProfileStorageError::DirectoryNotPrivate => {
            McpServerStorageError::DirectoryNotPrivate
        }
        ProviderProfileStorageError::DatabaseUnavailable
        | ProviderProfileStorageError::DatabaseCorrupt => {
            McpServerStorageError::DatabaseUnavailable
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_test_parent(label: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock is after Unix epoch")
            .as_nanos();
        win_desktop_utils::local_app_data(&format!(
            "Capri-M0007-{label}-{}-{nonce}",
            std::process::id()
        ))
        .expect("LocalAppData Known Folder is available")
    }

    #[test]
    fn creates_audits_and_opens_private_profile_storage() {
        let test_parent = unique_test_parent("private");
        std::fs::create_dir(&test_parent).expect("test parent should be created");
        let directory = test_parent.join(APPLICATION_DIRECTORY);

        let repository = open_repository_in_directory(&directory)
            .expect("new private storage directory should pass ACL audit");
        assert!(repository.list_profiles().unwrap().is_empty());
        let user_sid = process_user().unwrap().unwrap();
        audit_private_directory(&directory, &user_sid)
            .expect("database file should inherit the protected directory ACL");
        drop(repository);
        std::fs::remove_dir_all(&test_parent).expect("test directory should be removed");
    }

    #[test]
    fn audit_store_reopens_inside_the_protected_application_directory() {
        let test_parent = unique_test_parent("audit");
        std::fs::create_dir(&test_parent).expect("test parent should be created");
        let directory = test_parent.join(APPLICATION_DIRECTORY);

        let sink = open_tool_audit_in_directory(&directory)
            .expect("audit database should open in a newly protected directory");
        assert!(directory.join(TOOL_AUDIT_DATABASE_FILE).is_file());
        drop(sink);

        let reopened = open_tool_audit_in_directory(&directory)
            .expect("audit database should reopen under the same ACL");
        let user_sid = process_user().unwrap().unwrap();
        audit_private_directory(&directory, &user_sid)
            .expect("audit database should inherit the protected directory ACL");
        drop(reopened);

        std::fs::remove_dir_all(&test_parent).expect("test directory should be removed");
    }

    #[test]
    fn skill_catalog_uses_private_local_app_data_and_reopens() {
        let test_parent = unique_test_parent("skills");
        std::fs::create_dir(&test_parent).expect("test parent should be created");
        let directory = test_parent.join(APPLICATION_DIRECTORY);

        let store = open_skill_catalog_store_in_directory(&directory)
            .expect("Skill catalog should open under the protected application directory");
        assert!(directory.join(SKILL_CATALOG_DATABASE_FILE).is_file());
        let user_sid = process_user().unwrap().unwrap();
        audit_private_directory(&directory, &user_sid)
            .expect("Skill database should inherit the private directory ACL");
        drop(store);

        let reopened = open_skill_catalog_store_in_directory(&directory)
            .expect("Skill catalog should reopen after process restart");
        assert!(reopened.load_packages().unwrap().is_empty());
        drop(reopened);
        std::fs::remove_dir_all(&test_parent).expect("test directory should be removed");
    }

    #[test]
    fn refuses_preexisting_directory_with_untrusted_writer_without_repairing_it() {
        let test_parent = unique_test_parent("untrusted");
        std::fs::create_dir(&test_parent).expect("test parent should be created");
        let directory = test_parent.join(APPLICATION_DIRECTORY);

        let user_sid = process_user().unwrap().unwrap();
        let sddl = format!("O:{user_sid}D:P(A;OICI;FA;;;WD)");
        let descriptor = SecurityDescriptor::from_sddl(&sddl).unwrap();
        create_directory(&directory, &descriptor).unwrap();

        let result = open_repository_in_directory(&directory);
        assert!(matches!(
            result,
            Err(ProviderProfileStorageError::DirectoryNotPrivate)
        ));
        let audit_result = open_tool_audit_in_directory(&directory);
        assert!(matches!(
            audit_result,
            Err(ToolAuditStorageError::DirectoryNotPrivate)
        ));
        std::fs::remove_dir_all(&test_parent).expect("test directory should be removed");
    }

    #[test]
    fn rejects_non_application_directory_names() {
        let directory = unique_test_parent("wrong-name").join("NotCapri");
        assert!(matches!(
            open_repository_in_directory(&directory),
            Err(ProviderProfileStorageError::InvalidApplicationPath)
        ));
    }
}
