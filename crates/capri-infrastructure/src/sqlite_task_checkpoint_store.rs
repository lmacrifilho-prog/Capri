//! Durable, append-only SQLite checkpoints for agent/task orchestration.
//!
//! The schema stores state and sanitized metadata only. Prompts, model outputs,
//! credentials, raw tool arguments and approval handles are deliberately absent.

#![forbid(unsafe_code)]

use capri_application::agent_orchestration::{
    CheckpointFailure, TaskCheckpoint, TaskCheckpointFingerprints, TaskCheckpointStore,
    TaskSnapshot,
};
use capri_domain::tasks::{RetrySafety, SideEffectState, TaskId, TaskState};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use sha2::{Digest, Sha256};
use std::fmt::Write as _;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

const SCHEMA_V1_CHECKSUM: &str = "51671ee26ae598e612954cd97cada209079af14e7b79a4d5f35bc1e69c520fa0";

const MIGRATIONS_TABLE_SQL: &str = "
CREATE TABLE IF NOT EXISTS capri_task_checkpoint_migrations (
    version INTEGER NOT NULL PRIMARY KEY,
    checksum TEXT NOT NULL
);
";

const MIGRATION_V1_SQL: &str = "
CREATE TABLE task_run_checkpoints (
    run_id TEXT NOT NULL CHECK (length(run_id) BETWEEN 1 AND 96),
    sequence INTEGER NOT NULL CHECK (sequence > 0),
    snapshot_count INTEGER NOT NULL CHECK (snapshot_count BETWEEN 1 AND 128),
    model_tokens_used INTEGER NOT NULL CHECK (model_tokens_used BETWEEN 0 AND 65536),
    audit_sequence INTEGER NOT NULL CHECK (audit_sequence >= 0),
    run_started_at_unix_ms INTEGER NOT NULL CHECK (run_started_at_unix_ms > 0),
    graph_fingerprint TEXT NOT NULL CHECK (length(graph_fingerprint) = 64),
    budget_fingerprint TEXT NOT NULL CHECK (length(budget_fingerprint) = 64),
    PRIMARY KEY (run_id, sequence)
) WITHOUT ROWID;
CREATE TABLE task_checkpoint_entries (
    run_id TEXT NOT NULL,
    sequence INTEGER NOT NULL,
    task_id TEXT NOT NULL CHECK (length(task_id) BETWEEN 1 AND 96),
    state TEXT NOT NULL CHECK (state IN (
        'queued', 'ready', 'running', 'waiting_approval', 'cancelling',
        'succeeded', 'failed', 'cancelled', 'timed_out', 'blocked', 'outcome_unknown'
    )),
    attempts INTEGER NOT NULL CHECK (attempts BETWEEN 0 AND 100),
    side_effect_state TEXT NOT NULL CHECK (side_effect_state IN (
        'not_started', 'started', 'completed', 'outcome_unknown'
    )),
    retry_safety TEXT NOT NULL CHECK (retry_safety IN ('idempotent', 'non_idempotent')),
    PRIMARY KEY (run_id, sequence, task_id),
    FOREIGN KEY (run_id, sequence)
        REFERENCES task_run_checkpoints(run_id, sequence) ON DELETE CASCADE
) WITHOUT ROWID;
CREATE INDEX task_checkpoint_entries_by_state
    ON task_checkpoint_entries(run_id, sequence, state);
";

fn migration_checksum(sql: &str) -> String {
    let digest = Sha256::digest(sql.as_bytes());
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

#[derive(Debug)]
pub struct SqliteTaskCheckpointStore {
    connection: Mutex<Connection>,
}

impl SqliteTaskCheckpointStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, CheckpointFailure> {
        let connection = Connection::open(path).map_err(|_| CheckpointFailure::Unavailable)?;
        Self::new(connection)
    }

    pub fn new(connection: Connection) -> Result<Self, CheckpointFailure> {
        connection
            .busy_timeout(Duration::from_secs(5))
            .map_err(|_| CheckpointFailure::Unavailable)?;
        connection
            .execute_batch("PRAGMA foreign_keys = ON;")
            .map_err(|_| CheckpointFailure::Unavailable)?;
        let store = Self {
            connection: Mutex::new(connection),
        };
        store.initialize_schema()?;
        Ok(store)
    }

    fn initialize_schema(&self) -> Result<(), CheckpointFailure> {
        if migration_checksum(MIGRATION_V1_SQL) != SCHEMA_V1_CHECKSUM {
            return Err(CheckpointFailure::CorruptData);
        }
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| CheckpointFailure::Unavailable)?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| CheckpointFailure::Unavailable)?;
        transaction
            .execute_batch(MIGRATIONS_TABLE_SQL)
            .map_err(|_| CheckpointFailure::Unavailable)?;

        let version: i64 = transaction
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM capri_task_checkpoint_migrations",
                [],
                |row| row.get(0),
            )
            .map_err(|_| CheckpointFailure::CorruptData)?;

        match version {
            0 => {
                let table_exists: bool = transaction
                    .query_row(
                        "SELECT EXISTS(
                            SELECT 1 FROM sqlite_master
                            WHERE type='table' AND name IN (
                                'task_run_checkpoints', 'task_checkpoint_entries'
                            )
                        )",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| CheckpointFailure::CorruptData)?;
                if table_exists {
                    return Err(CheckpointFailure::CorruptData);
                }
                transaction
                    .execute_batch(MIGRATION_V1_SQL)
                    .map_err(|_| CheckpointFailure::Unavailable)?;
                transaction
                    .execute(
                        "INSERT INTO capri_task_checkpoint_migrations(version, checksum)
                         VALUES (1, ?1)",
                        [SCHEMA_V1_CHECKSUM],
                    )
                    .map_err(|_| CheckpointFailure::Unavailable)?;
            }
            1 => {
                let checksum: String = transaction
                    .query_row(
                        "SELECT checksum FROM capri_task_checkpoint_migrations WHERE version=1",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| CheckpointFailure::CorruptData)?;
                let tables_exist: bool = transaction
                    .query_row(
                        "SELECT
                            EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='task_run_checkpoints')
                            AND EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='task_checkpoint_entries')",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| CheckpointFailure::CorruptData)?;
                if checksum != SCHEMA_V1_CHECKSUM || !tables_exist {
                    return Err(CheckpointFailure::CorruptData);
                }
            }
            _ => return Err(CheckpointFailure::CorruptData),
        }

        transaction
            .commit()
            .map_err(|_| CheckpointFailure::Unavailable)
    }
}

impl TaskCheckpointStore for SqliteTaskCheckpointStore {
    fn save_checkpoint(&self, checkpoint: &TaskCheckpoint) -> Result<(), CheckpointFailure> {
        let sequence =
            i64::try_from(checkpoint.sequence()).map_err(|_| CheckpointFailure::CorruptData)?;
        if checkpoint.snapshots().is_empty()
            || checkpoint.snapshots().len() > 128
            || checkpoint.graph_fingerprint().len() != 64
            || !checkpoint
                .graph_fingerprint()
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit())
            || checkpoint.budget_fingerprint().len() != 64
            || !checkpoint
                .budget_fingerprint()
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit())
        {
            return Err(CheckpointFailure::CorruptData);
        }

        let mut connection = self
            .connection
            .lock()
            .map_err(|_| CheckpointFailure::Unavailable)?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| CheckpointFailure::Unavailable)?;

        let previous_sequence: i64 = transaction
            .query_row(
                "SELECT COALESCE(MAX(sequence), 0)
                 FROM task_run_checkpoints WHERE run_id=?1",
                [checkpoint.run_id()],
                |row| row.get(0),
            )
            .map_err(|_| CheckpointFailure::Unavailable)?;
        let snapshot_count = i64::try_from(checkpoint.snapshots().len())
            .map_err(|_| CheckpointFailure::CorruptData)?;
        if checkpoint
            .snapshots()
            .iter()
            .any(|snapshot| snapshot.attempts > 100)
        {
            return Err(CheckpointFailure::CorruptData);
        }
        if sequence <= previous_sequence {
            if sequence != previous_sequence {
                return Err(CheckpointFailure::StaleSequence);
            }
            let stored_metadata: Option<(i64, i64, i64, i64, String, String)> = transaction
                .query_row(
                    "SELECT snapshot_count, model_tokens_used, audit_sequence, run_started_at_unix_ms, graph_fingerprint, budget_fingerprint
                     FROM task_run_checkpoints WHERE run_id=?1 AND sequence=?2",
                    params![checkpoint.run_id(), sequence],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?)),
                )
                .optional()
                .map_err(|_| CheckpointFailure::Unavailable)?;
            if stored_metadata
                != Some((
                    snapshot_count,
                    i64::from(checkpoint.model_tokens_used()),
                    i64::try_from(checkpoint.audit_sequence())
                        .map_err(|_| CheckpointFailure::CorruptData)?,
                    checkpoint.run_started_at_unix_ms(),
                    checkpoint.graph_fingerprint().to_owned(),
                    checkpoint.budget_fingerprint().to_owned(),
                ))
            {
                return Err(CheckpointFailure::StaleSequence);
            }
            for snapshot in checkpoint.snapshots() {
                let stored: Option<(String, i64, String, String)> = transaction
                    .query_row(
                        "SELECT state, attempts, side_effect_state, retry_safety
                         FROM task_checkpoint_entries
                         WHERE run_id=?1 AND sequence=?2 AND task_id=?3",
                        params![checkpoint.run_id(), sequence, snapshot.task_id.as_str()],
                        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
                    )
                    .optional()
                    .map_err(|_| CheckpointFailure::Unavailable)?;
                let expected = (
                    task_state_text(snapshot.state).to_owned(),
                    i64::from(snapshot.attempts),
                    side_effect_text(snapshot.side_effect_state).to_owned(),
                    retry_safety_text(snapshot.retry_safety).to_owned(),
                );
                if stored.as_ref() != Some(&expected) {
                    return Err(CheckpointFailure::StaleSequence);
                }
            }
            // Exact replay after an ambiguous commit is idempotent.
            return transaction
                .commit()
                .map_err(|_| CheckpointFailure::Unavailable);
        }
        transaction
            .execute(
                "INSERT INTO task_run_checkpoints(
                    run_id, sequence, snapshot_count, model_tokens_used,
                    audit_sequence, run_started_at_unix_ms, graph_fingerprint, budget_fingerprint
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    checkpoint.run_id(),
                    sequence,
                    snapshot_count,
                    i64::from(checkpoint.model_tokens_used()),
                    i64::try_from(checkpoint.audit_sequence())
                        .map_err(|_| CheckpointFailure::CorruptData)?,
                    checkpoint.run_started_at_unix_ms(),
                    checkpoint.graph_fingerprint(),
                    checkpoint.budget_fingerprint(),
                ],
            )
            .map_err(|_| CheckpointFailure::Unavailable)?;

        for snapshot in checkpoint.snapshots() {
            let attempts = i64::from(snapshot.attempts);
            transaction
                .execute(
                    "INSERT INTO task_checkpoint_entries(
                        run_id, sequence, task_id, state, attempts,
                        side_effect_state, retry_safety
                    ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                    params![
                        checkpoint.run_id(),
                        sequence,
                        snapshot.task_id.as_str(),
                        task_state_text(snapshot.state),
                        attempts,
                        side_effect_text(snapshot.side_effect_state),
                        retry_safety_text(snapshot.retry_safety),
                    ],
                )
                .map_err(|_| CheckpointFailure::Unavailable)?;
        }

        transaction
            .commit()
            .map_err(|_| CheckpointFailure::Unavailable)
    }

    fn load_latest(&self, run_id: &str) -> Result<Option<TaskCheckpoint>, CheckpointFailure> {
        if run_id.is_empty()
            || run_id.len() > 96
            || !run_id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
        {
            return Err(CheckpointFailure::CorruptData);
        }

        let connection = self
            .connection
            .lock()
            .map_err(|_| CheckpointFailure::Unavailable)?;
        let metadata: Option<(i64, i64, i64, i64, i64, String, String)> = connection
            .query_row(
                "SELECT sequence, snapshot_count, model_tokens_used, audit_sequence, run_started_at_unix_ms, graph_fingerprint, budget_fingerprint
                 FROM task_run_checkpoints WHERE run_id=?1
                 ORDER BY sequence DESC LIMIT 1",
                [run_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?, row.get(6)?)),
            )
            .optional()
            .map_err(|_| CheckpointFailure::Unavailable)?;

        let Some((
            sequence,
            expected_count,
            model_tokens_used,
            audit_sequence,
            run_started_at,
            graph_fingerprint,
            budget_fingerprint,
        )) = metadata
        else {
            return Ok(None);
        };
        let mut statement = connection
            .prepare(
                "SELECT task_id, state, attempts, side_effect_state, retry_safety
                 FROM task_checkpoint_entries
                 WHERE run_id=?1 AND sequence=?2 ORDER BY task_id",
            )
            .map_err(|_| CheckpointFailure::Unavailable)?;
        let rows = statement
            .query_map(params![run_id, sequence], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                ))
            })
            .map_err(|_| CheckpointFailure::Unavailable)?;

        let mut snapshots = Vec::new();
        for row in rows {
            let (task_id, state, attempts, effect, retry_safety) =
                row.map_err(|_| CheckpointFailure::CorruptData)?;
            let task_id = TaskId::new(task_id).map_err(|_| CheckpointFailure::CorruptData)?;
            let attempts = u16::try_from(attempts).map_err(|_| CheckpointFailure::CorruptData)?;
            snapshots.push(TaskSnapshot {
                task_id,
                state: parse_task_state(&state)?,
                attempts,
                side_effect_state: parse_side_effect(&effect)?,
                retry_safety: parse_retry_safety(&retry_safety)?,
            });
        }

        if i64::try_from(snapshots.len()).map_err(|_| CheckpointFailure::CorruptData)?
            != expected_count
        {
            return Err(CheckpointFailure::CorruptData);
        }
        let sequence = u64::try_from(sequence).map_err(|_| CheckpointFailure::CorruptData)?;
        let model_tokens_used =
            u32::try_from(model_tokens_used).map_err(|_| CheckpointFailure::CorruptData)?;
        let audit_sequence =
            u64::try_from(audit_sequence).map_err(|_| CheckpointFailure::CorruptData)?;
        TaskCheckpoint::new_with_graph_budget_progress(
            run_id.to_owned(),
            sequence,
            model_tokens_used,
            audit_sequence,
            run_started_at,
            TaskCheckpointFingerprints::new(graph_fingerprint, budget_fingerprint),
            snapshots,
        )
        .map(Some)
        .map_err(|_| CheckpointFailure::CorruptData)
    }
}

fn task_state_text(state: TaskState) -> &'static str {
    match state {
        TaskState::Queued => "queued",
        TaskState::Ready => "ready",
        TaskState::Running => "running",
        TaskState::WaitingApproval => "waiting_approval",
        TaskState::Cancelling => "cancelling",
        TaskState::Succeeded => "succeeded",
        TaskState::Failed => "failed",
        TaskState::Cancelled => "cancelled",
        TaskState::TimedOut => "timed_out",
        TaskState::Blocked => "blocked",
        TaskState::OutcomeUnknown => "outcome_unknown",
    }
}

fn parse_task_state(value: &str) -> Result<TaskState, CheckpointFailure> {
    match value {
        "queued" => Ok(TaskState::Queued),
        "ready" => Ok(TaskState::Ready),
        "running" => Ok(TaskState::Running),
        "waiting_approval" => Ok(TaskState::WaitingApproval),
        "cancelling" => Ok(TaskState::Cancelling),
        "succeeded" => Ok(TaskState::Succeeded),
        "failed" => Ok(TaskState::Failed),
        "cancelled" => Ok(TaskState::Cancelled),
        "timed_out" => Ok(TaskState::TimedOut),
        "blocked" => Ok(TaskState::Blocked),
        "outcome_unknown" => Ok(TaskState::OutcomeUnknown),
        _ => Err(CheckpointFailure::CorruptData),
    }
}

fn side_effect_text(effect: SideEffectState) -> &'static str {
    match effect {
        SideEffectState::NotStarted => "not_started",
        SideEffectState::Started => "started",
        SideEffectState::Completed => "completed",
        SideEffectState::OutcomeUnknown => "outcome_unknown",
    }
}

fn parse_side_effect(value: &str) -> Result<SideEffectState, CheckpointFailure> {
    match value {
        "not_started" => Ok(SideEffectState::NotStarted),
        "started" => Ok(SideEffectState::Started),
        "completed" => Ok(SideEffectState::Completed),
        "outcome_unknown" => Ok(SideEffectState::OutcomeUnknown),
        _ => Err(CheckpointFailure::CorruptData),
    }
}

fn retry_safety_text(safety: RetrySafety) -> &'static str {
    match safety {
        RetrySafety::Idempotent => "idempotent",
        RetrySafety::NonIdempotent => "non_idempotent",
    }
}

fn parse_retry_safety(value: &str) -> Result<RetrySafety, CheckpointFailure> {
    match value {
        "idempotent" => Ok(RetrySafety::Idempotent),
        "non_idempotent" => Ok(RetrySafety::NonIdempotent),
        _ => Err(CheckpointFailure::CorruptData),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;
    use std::collections::BTreeSet;

    fn graph_fingerprint() -> String {
        capri_domain::tasks::TaskGraph::new(vec![
            capri_domain::tasks::TaskDefinition::new(
                TaskId::new("task-0001").unwrap(),
                None,
                Vec::new(),
                "checkpoint fixture",
                BTreeSet::new(),
            )
            .unwrap(),
        ])
        .unwrap()
        .fingerprint()
    }

    fn budget_fingerprint() -> String {
        capri_domain::tasks::TaskBudget::new(1, 1, 8, 60_000, 16_384, 32_768)
            .unwrap()
            .fingerprint()
    }

    fn checkpoint(sequence: u64, state: TaskState) -> TaskCheckpoint {
        TaskCheckpoint::new_with_graph_budget_progress(
            "run-0001",
            sequence,
            0,
            0,
            1_800_000_000_000,
            TaskCheckpointFingerprints::new(graph_fingerprint(), budget_fingerprint()),
            vec![TaskSnapshot {
                task_id: TaskId::new("task-0001").unwrap(),
                state,
                attempts: 2,
                side_effect_state: SideEffectState::OutcomeUnknown,
                retry_safety: RetrySafety::NonIdempotent,
            }],
        )
        .unwrap()
    }

    #[test]
    fn latest_checkpoint_round_trips_and_rejects_stale_sequence() {
        let store = SqliteTaskCheckpointStore::new(Connection::open_in_memory().unwrap()).unwrap();
        let first = checkpoint(1, TaskState::OutcomeUnknown);
        store.save_checkpoint(&first).unwrap();
        assert_eq!(store.load_latest("run-0001").unwrap(), Some(first));
        assert_eq!(
            store.save_checkpoint(&checkpoint(1, TaskState::Succeeded)),
            Err(CheckpointFailure::StaleSequence)
        );

        let second = checkpoint(2, TaskState::Succeeded);
        store.save_checkpoint(&second).unwrap();
        assert_eq!(store.load_latest("run-0001").unwrap(), Some(second));
        assert_eq!(store.load_latest("missing-run").unwrap(), None);
    }

    #[test]
    fn exact_checkpoint_replay_after_ambiguous_commit_is_idempotent() {
        let store = SqliteTaskCheckpointStore::new(Connection::open_in_memory().unwrap()).unwrap();
        let saved = checkpoint(1, TaskState::Succeeded);
        store.save_checkpoint(&saved).unwrap();
        assert_eq!(store.save_checkpoint(&saved), Ok(()));
        assert_eq!(store.load_latest("run-0001").unwrap(), Some(saved));
    }

    #[test]
    fn checkpoint_persists_cumulative_model_token_usage() {
        let store = SqliteTaskCheckpointStore::new(Connection::open_in_memory().unwrap()).unwrap();
        let saved = TaskCheckpoint::new_with_graph_budget_progress(
            "run-0001",
            1,
            12_345,
            7,
            1_800_000_000_000,
            TaskCheckpointFingerprints::new(graph_fingerprint(), budget_fingerprint()),
            vec![TaskSnapshot {
                task_id: TaskId::new("task-0001").unwrap(),
                state: TaskState::Running,
                attempts: 1,
                side_effect_state: SideEffectState::NotStarted,
                retry_safety: RetrySafety::Idempotent,
            }],
        )
        .unwrap();
        store.save_checkpoint(&saved).unwrap();
        let loaded = store.load_latest("run-0001").unwrap().unwrap();
        assert_eq!(loaded.model_tokens_used(), 12_345);
        assert_eq!(loaded, saved);
        assert_eq!(store.save_checkpoint(&saved), Ok(()));
    }

    #[test]
    fn migration_checksum_matches_the_versioned_sql() {
        assert_eq!(migration_checksum(MIGRATION_V1_SQL), SCHEMA_V1_CHECKSUM);
    }

    #[test]
    fn checkpoint_survives_closing_and_reopening_the_sqlite_database() {
        use std::time::{SystemTime, UNIX_EPOCH};

        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "capri-task-checkpoint-{}-{unique}.sqlite3",
            std::process::id()
        ));
        let expected = checkpoint(1, TaskState::OutcomeUnknown);

        {
            let store = SqliteTaskCheckpointStore::open(&path).unwrap();
            store.save_checkpoint(&expected).unwrap();
        }

        {
            let reopened = SqliteTaskCheckpointStore::open(&path).unwrap();
            assert_eq!(reopened.load_latest("run-0001").unwrap(), Some(expected));
        }

        std::fs::remove_file(path).unwrap();
    }
}
