//! Durable registry of the single recoverable agent-run definition.
//!
//! The objective and bounded permissions are stored only under the protected
//! user-private Capri directory. Audit events and effect state remain in their
//! dedicated append-only stores.

#![forbid(unsafe_code)]

use capri_application::agent_orchestration::{
    AgentRunDefinition, AgentRunDefinitionFailure, AgentRunDefinitionStore,
};
use capri_domain::tasks::{TaskBudget, TaskDefinition, TaskGraph, TaskId};
use capri_domain::tools::ToolPermission;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

const MAX_PERSISTED_GRAPH_BYTES: usize = 4 * 1024 * 1024;
const MAX_PERSISTED_GRAPH_TASKS: usize = 128;

const MIGRATION_V1_SQL: &str = "
CREATE TABLE IF NOT EXISTS capri_agent_run_definitions (
    run_id TEXT NOT NULL PRIMARY KEY CHECK (length(run_id) BETWEEN 1 AND 96),
    objective TEXT NOT NULL CHECK (length(objective) BETWEEN 1 AND 16384),
    profile_id TEXT NOT NULL CHECK (length(profile_id) BETWEEN 1 AND 96),
    permissions TEXT NOT NULL,
    max_depth INTEGER NOT NULL CHECK (max_depth BETWEEN 0 AND 4),
    max_concurrency INTEGER NOT NULL CHECK (max_concurrency BETWEEN 1 AND 4),
    max_iterations INTEGER NOT NULL CHECK (max_iterations BETWEEN 1 AND 100),
    max_model_tokens INTEGER NOT NULL CHECK (max_model_tokens BETWEEN 1 AND 65536),
    max_runtime_ms INTEGER NOT NULL CHECK (max_runtime_ms BETWEEN 1 AND 600000),
    max_context_bytes INTEGER NOT NULL CHECK (max_context_bytes BETWEEN 1 AND 262144),
    max_output_bytes INTEGER NOT NULL CHECK (max_output_bytes BETWEEN 1 AND 1048576),
    status TEXT NOT NULL CHECK (status IN ('active', 'terminal')),
    created_at_unix_ms INTEGER NOT NULL CHECK (created_at_unix_ms > 0)
);
CREATE UNIQUE INDEX IF NOT EXISTS capri_single_active_agent_run
    ON capri_agent_run_definitions(status) WHERE status = 'active';
";

const MIGRATION_V2_SQL: &str = "
ALTER TABLE capri_agent_run_definitions
    ADD COLUMN graph TEXT NOT NULL DEFAULT ''
    CHECK (length(graph) <= 4194304);
";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SqliteAgentRunStoreFailure {
    Unavailable,
    CorruptData,
}

#[derive(Debug)]
pub struct SqliteAgentRunDefinitionStore {
    connection: Mutex<Connection>,
}

impl SqliteAgentRunDefinitionStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, SqliteAgentRunStoreFailure> {
        let connection =
            Connection::open(path).map_err(|_| SqliteAgentRunStoreFailure::Unavailable)?;
        Self::new(connection)
    }

    pub fn new(mut connection: Connection) -> Result<Self, SqliteAgentRunStoreFailure> {
        connection
            .busy_timeout(Duration::from_secs(5))
            .map_err(|_| SqliteAgentRunStoreFailure::Unavailable)?;
        connection
            .execute_batch(MIGRATION_V1_SQL)
            .map_err(|_| SqliteAgentRunStoreFailure::CorruptData)?;

        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| SqliteAgentRunStoreFailure::Unavailable)?;
        let has_graph_column: bool = transaction
            .query_row(
                "SELECT EXISTS(
                    SELECT 1 FROM pragma_table_info('capri_agent_run_definitions')
                    WHERE name='graph'
                )",
                [],
                |row| row.get(0),
            )
            .map_err(|_| SqliteAgentRunStoreFailure::CorruptData)?;
        if !has_graph_column {
            transaction
                .execute_batch(MIGRATION_V2_SQL)
                .map_err(|_| SqliteAgentRunStoreFailure::CorruptData)?;
        }
        transaction
            .commit()
            .map_err(|_| SqliteAgentRunStoreFailure::Unavailable)?;

        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    fn connection(
        &self,
    ) -> Result<std::sync::MutexGuard<'_, Connection>, AgentRunDefinitionFailure> {
        self.connection
            .lock()
            .map_err(|_| AgentRunDefinitionFailure::Unavailable)
    }
}

fn encode_permissions(permissions: &BTreeSet<ToolPermission>) -> String {
    permissions
        .iter()
        .map(|permission| match permission {
            ToolPermission::ReadConversation => "read_conversation",
            ToolPermission::ReadWorkspace => "read_workspace",
            ToolPermission::WriteWorkspace => "write_workspace",
            ToolPermission::NetworkAccess => "network_access",
            ToolPermission::ClipboardRead => "clipboard_read",
            ToolPermission::ClipboardWrite => "clipboard_write",
            ToolPermission::DesktopObserve => "desktop_observe",
            ToolPermission::DesktopInteract => "desktop_interact",
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn decode_permissions(
    encoded: &str,
) -> Result<BTreeSet<ToolPermission>, AgentRunDefinitionFailure> {
    let mut permissions = BTreeSet::new();
    if encoded.is_empty() {
        return Ok(permissions);
    }
    for value in encoded.split(',') {
        let permission = match value {
            "read_conversation" => ToolPermission::ReadConversation,
            "read_workspace" => ToolPermission::ReadWorkspace,
            "write_workspace" => ToolPermission::WriteWorkspace,
            "network_access" => ToolPermission::NetworkAccess,
            "clipboard_read" => ToolPermission::ClipboardRead,
            "clipboard_write" => ToolPermission::ClipboardWrite,
            "desktop_observe" => ToolPermission::DesktopObserve,
            "desktop_interact" => ToolPermission::DesktopInteract,
            _ => return Err(AgentRunDefinitionFailure::CorruptData),
        };
        if !permissions.insert(permission) {
            return Err(AgentRunDefinitionFailure::CorruptData);
        }
    }
    Ok(permissions)
}

fn encode_graph(graph: &TaskGraph) -> Result<String, AgentRunDefinitionFailure> {
    let tasks: Vec<_> = graph
        .tasks()
        .map(|task| {
            serde_json::json!({
                "id": task.id().as_str(),
                "parent_id": task.parent_id().map(TaskId::as_str),
                "dependencies": task
                    .dependencies()
                    .iter()
                    .map(TaskId::as_str)
                    .collect::<Vec<_>>(),
                "objective": task.objective(),
                "permissions": encode_permissions(task.declared_permissions()),
            })
        })
        .collect();
    let encoded =
        serde_json::to_string(&tasks).map_err(|_| AgentRunDefinitionFailure::InvalidData)?;
    if encoded.len() > MAX_PERSISTED_GRAPH_BYTES {
        return Err(AgentRunDefinitionFailure::InvalidData);
    }
    Ok(encoded)
}

fn decode_graph(encoded: &str) -> Result<TaskGraph, AgentRunDefinitionFailure> {
    if encoded.is_empty() || encoded.len() > MAX_PERSISTED_GRAPH_BYTES {
        return Err(AgentRunDefinitionFailure::CorruptData);
    }
    let value: serde_json::Value =
        serde_json::from_str(encoded).map_err(|_| AgentRunDefinitionFailure::CorruptData)?;
    let tasks = value
        .as_array()
        .filter(|tasks| !tasks.is_empty() && tasks.len() <= MAX_PERSISTED_GRAPH_TASKS)
        .ok_or(AgentRunDefinitionFailure::CorruptData)?;

    let mut definitions = Vec::with_capacity(tasks.len());
    for task in tasks {
        let id = TaskId::new(
            task.get("id")
                .and_then(serde_json::Value::as_str)
                .ok_or(AgentRunDefinitionFailure::CorruptData)?
                .to_owned(),
        )
        .map_err(|_| AgentRunDefinitionFailure::CorruptData)?;
        let parent_id = match task
            .get("parent_id")
            .ok_or(AgentRunDefinitionFailure::CorruptData)?
        {
            serde_json::Value::Null => None,
            value => Some(
                TaskId::new(
                    value
                        .as_str()
                        .ok_or(AgentRunDefinitionFailure::CorruptData)?
                        .to_owned(),
                )
                .map_err(|_| AgentRunDefinitionFailure::CorruptData)?,
            ),
        };
        let dependencies_value = task
            .get("dependencies")
            .and_then(serde_json::Value::as_array)
            .ok_or(AgentRunDefinitionFailure::CorruptData)?;
        let mut dependencies = Vec::with_capacity(dependencies_value.len());
        for dependency in dependencies_value {
            dependencies.push(
                TaskId::new(
                    dependency
                        .as_str()
                        .ok_or(AgentRunDefinitionFailure::CorruptData)?
                        .to_owned(),
                )
                .map_err(|_| AgentRunDefinitionFailure::CorruptData)?,
            );
        }
        let objective = task
            .get("objective")
            .and_then(serde_json::Value::as_str)
            .ok_or(AgentRunDefinitionFailure::CorruptData)?;
        let permissions = decode_permissions(
            task.get("permissions")
                .and_then(serde_json::Value::as_str)
                .ok_or(AgentRunDefinitionFailure::CorruptData)?,
        )?;
        definitions.push(
            TaskDefinition::new(
                id,
                parent_id,
                dependencies,
                objective.to_owned(),
                permissions,
            )
            .map_err(|_| AgentRunDefinitionFailure::CorruptData)?,
        );
    }
    TaskGraph::new(definitions).map_err(|_| AgentRunDefinitionFailure::CorruptData)
}

impl AgentRunDefinitionStore for SqliteAgentRunDefinitionStore {
    fn create_active(
        &self,
        definition: &AgentRunDefinition,
    ) -> Result<(), AgentRunDefinitionFailure> {
        let mut connection = self.connection()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| AgentRunDefinitionFailure::Unavailable)?;
        let active: bool = transaction
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM capri_agent_run_definitions WHERE status='active')",
                [],
                |row| row.get(0),
            )
            .map_err(|_| AgentRunDefinitionFailure::CorruptData)?;
        if active {
            return Err(AgentRunDefinitionFailure::AlreadyActive);
        }
        let budget = definition.budget();
        let graph = encode_graph(definition.graph())?;
        let now = i64::try_from(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|_| AgentRunDefinitionFailure::Unavailable)?
                .as_millis(),
        )
        .map_err(|_| AgentRunDefinitionFailure::Unavailable)?;
        if now <= 0 {
            return Err(AgentRunDefinitionFailure::InvalidData);
        }
        transaction
            .execute(
                "INSERT INTO capri_agent_run_definitions(
                    run_id, objective, profile_id, permissions, max_depth,
                    max_concurrency, max_iterations, max_model_tokens, max_runtime_ms,
                    max_context_bytes, max_output_bytes, status, created_at_unix_ms, graph
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 'active', ?12, ?13)",
                params![
                    definition.run_id(),
                    definition.objective(),
                    definition.profile_id(),
                    encode_permissions(definition.permissions()),
                    i64::from(budget.max_depth()),
                    i64::from(budget.max_concurrency()),
                    i64::from(budget.max_iterations()),
                    i64::from(budget.max_model_tokens()),
                    i64::try_from(budget.max_runtime_ms())
                        .map_err(|_| AgentRunDefinitionFailure::InvalidData)?,
                    i64::try_from(budget.max_context_bytes())
                        .map_err(|_| AgentRunDefinitionFailure::InvalidData)?,
                    i64::try_from(budget.max_output_bytes())
                        .map_err(|_| AgentRunDefinitionFailure::InvalidData)?,
                    now,
                    graph
                ],
            )
            .map_err(|error| {
                if matches!(error, rusqlite::Error::SqliteFailure(_, _)) {
                    AgentRunDefinitionFailure::AlreadyActive
                } else {
                    AgentRunDefinitionFailure::Unavailable
                }
            })?;
        transaction
            .commit()
            .map_err(|_| AgentRunDefinitionFailure::Unavailable)
    }

    fn load_active(&self) -> Result<Option<AgentRunDefinition>, AgentRunDefinitionFailure> {
        let connection = self.connection()?;
        let row = connection
            .query_row(
                "SELECT run_id, objective, profile_id, permissions, max_depth,
                        max_concurrency, max_iterations, max_model_tokens, max_runtime_ms,
                        max_context_bytes, max_output_bytes, graph
                 FROM capri_agent_run_definitions
                 WHERE status='active'
                 ORDER BY created_at_unix_ms DESC
                 LIMIT 1",
                [],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, i64>(4)?,
                        row.get::<_, i64>(5)?,
                        row.get::<_, i64>(6)?,
                        row.get::<_, i64>(7)?,
                        row.get::<_, i64>(8)?,
                        row.get::<_, i64>(9)?,
                        row.get::<_, i64>(10)?,
                        row.get::<_, String>(11)?,
                    ))
                },
            )
            .optional()
            .map_err(|_| AgentRunDefinitionFailure::CorruptData)?;
        let Some((
            run_id,
            objective,
            profile_id,
            permissions,
            depth,
            concurrency,
            iterations,
            tokens,
            runtime,
            context,
            output,
            encoded_graph,
        )) = row
        else {
            return Ok(None);
        };
        let budget = TaskBudget::new(
            u8::try_from(depth).map_err(|_| AgentRunDefinitionFailure::CorruptData)?,
            u8::try_from(concurrency).map_err(|_| AgentRunDefinitionFailure::CorruptData)?,
            u16::try_from(iterations).map_err(|_| AgentRunDefinitionFailure::CorruptData)?,
            u64::try_from(runtime).map_err(|_| AgentRunDefinitionFailure::CorruptData)?,
            usize::try_from(context).map_err(|_| AgentRunDefinitionFailure::CorruptData)?,
            usize::try_from(output).map_err(|_| AgentRunDefinitionFailure::CorruptData)?,
        )
        .and_then(|budget| {
            budget.with_model_token_budget(
                u32::try_from(tokens)
                    .map_err(|_| capri_domain::tasks::TaskValueFailure::InvalidBudget)?,
            )
        })
        .map_err(|_| AgentRunDefinitionFailure::CorruptData)?;
        let permissions = decode_permissions(&permissions)?;
        let definition = if encoded_graph.is_empty() {
            AgentRunDefinition::new(run_id, objective, profile_id, permissions, budget)
        } else {
            let graph = decode_graph(&encoded_graph)?;
            AgentRunDefinition::new_with_graph(
                run_id,
                objective,
                profile_id,
                permissions,
                budget,
                graph,
            )
        }
        .map_err(|_| AgentRunDefinitionFailure::CorruptData)?;
        Ok(Some(definition))
    }

    fn mark_terminal(&self, run_id: &str) -> Result<bool, AgentRunDefinitionFailure> {
        let connection = self.connection()?;
        let changed = connection
            .execute(
                "UPDATE capri_agent_run_definitions SET status='terminal'
                 WHERE run_id=?1 AND status='active'",
                [run_id],
            )
            .map_err(|_| AgentRunDefinitionFailure::Unavailable)?;
        Ok(changed == 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    fn definition() -> AgentRunDefinition {
        AgentRunDefinition::new(
            "run-restore-test",
            "Summarize a bounded local task",
            "profile-local",
            BTreeSet::from([ToolPermission::ReadConversation]),
            TaskBudget::new(0, 1, 1, 300_000, 4096, 16_384)
                .unwrap()
                .with_model_token_budget(4096)
                .unwrap(),
        )
        .unwrap()
    }

    fn dag_definition() -> AgentRunDefinition {
        let root_id = TaskId::new("task-research").unwrap();
        let graph_permissions = BTreeSet::from([
            ToolPermission::ReadConversation,
            ToolPermission::ReadWorkspace,
        ]);
        let root = TaskDefinition::new(
            root_id.clone(),
            None,
            Vec::new(),
            "Read the requested workspace material",
            graph_permissions.clone(),
        )
        .unwrap();
        let child = TaskDefinition::new(
            TaskId::new("task-summary").unwrap(),
            None,
            vec![root_id],
            "Summarize the material returned by the research task",
            BTreeSet::from([ToolPermission::ReadConversation]),
        )
        .unwrap();
        let graph = TaskGraph::new(vec![child, root]).unwrap();
        AgentRunDefinition::new_with_graph(
            "run-dag-restore-test",
            "Research and summarize a bounded workspace task",
            "profile-local",
            graph_permissions,
            TaskBudget::new(1, 1, 4, 300_000, 16_384, 32_768)
                .unwrap()
                .with_model_token_budget(8192)
                .unwrap(),
            graph,
        )
        .unwrap()
    }

    #[test]
    fn active_run_definition_round_trips_and_terminal_run_is_not_restored() {
        let store =
            SqliteAgentRunDefinitionStore::new(Connection::open_in_memory().unwrap()).unwrap();
        let original = dag_definition();
        store.create_active(&original).unwrap();
        assert_eq!(store.load_active().unwrap(), Some(original.clone()));
        assert_eq!(store.load_active().unwrap().unwrap().graph().len(), 2);
        assert_eq!(store.mark_terminal(original.run_id()).unwrap(), true);
        assert_eq!(store.load_active().unwrap(), None);
    }

    #[test]
    fn active_run_definition_survives_database_reopen_and_terminal_archive() {
        use std::time::{SystemTime, UNIX_EPOCH};

        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let directory = std::env::temp_dir().join(format!(
            "capri-agent-run-store-{}-{nonce}",
            std::process::id()
        ));
        std::fs::create_dir(&directory).unwrap();
        let database_path = directory.join("agent-run-definitions.sqlite3");
        let original = dag_definition();

        {
            let store = SqliteAgentRunDefinitionStore::open(&database_path).unwrap();
            store.create_active(&original).unwrap();
            assert_eq!(store.load_active().unwrap(), Some(original.clone()));
        }

        {
            let reopened = SqliteAgentRunDefinitionStore::open(&database_path).unwrap();
            assert_eq!(reopened.load_active().unwrap(), Some(original.clone()));
            assert!(reopened.mark_terminal(original.run_id()).unwrap());
        }

        {
            let reopened = SqliteAgentRunDefinitionStore::open(&database_path).unwrap();
            assert_eq!(reopened.load_active().unwrap(), None);
        }

        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn v1_active_run_migrates_to_legacy_single_task_graph() {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch(MIGRATION_V1_SQL).unwrap();
        connection
            .execute(
                "INSERT INTO capri_agent_run_definitions (
                    run_id, objective, profile_id, permissions, max_depth,
                    max_concurrency, max_iterations, max_model_tokens, max_runtime_ms,
                    max_context_bytes, max_output_bytes, status, created_at_unix_ms
                ) VALUES (
                    'legacy-run', 'Legacy bounded objective', 'profile-local',
                    'read_conversation', 0, 1, 1, 4096, 60000, 4096, 16384,
                    'active', 1
                )",
                [],
            )
            .unwrap();

        let store = SqliteAgentRunDefinitionStore::new(connection).unwrap();
        let restored = store.load_active().unwrap().unwrap();
        assert_eq!(restored.run_id(), "legacy-run");
        assert_eq!(restored.objective(), "Legacy bounded objective");
        assert_eq!(restored.graph().len(), 1);
        let legacy_task = restored
            .graph()
            .task(&TaskId::new("task-main").unwrap())
            .unwrap();
        assert_eq!(legacy_task.objective(), "Legacy bounded objective");
        assert_eq!(
            legacy_task.declared_permissions(),
            &BTreeSet::from([ToolPermission::ReadConversation])
        );
    }

    #[test]
    fn store_rejects_multiple_concurrent_active_runs() {
        let store =
            SqliteAgentRunDefinitionStore::new(Connection::open_in_memory().unwrap()).unwrap();
        store.create_active(&definition()).unwrap();
        let another = AgentRunDefinition::new(
            "another-run",
            "Another bounded task",
            "profile-local",
            BTreeSet::new(),
            TaskBudget::new(0, 1, 1, 60_000, 4096, 16_384).unwrap(),
        )
        .unwrap();
        assert_eq!(
            store.create_active(&another),
            Err(AgentRunDefinitionFailure::AlreadyActive)
        );
    }

    #[test]
    fn permission_decoder_rejects_unknown_or_duplicate_entries() {
        assert_eq!(
            decode_permissions("unknown"),
            Err(AgentRunDefinitionFailure::CorruptData)
        );
        assert_eq!(
            decode_permissions("read_conversation,read_conversation"),
            Err(AgentRunDefinitionFailure::CorruptData)
        );
    }
}
