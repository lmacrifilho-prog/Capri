//! Durable append-only audit log for task state transitions.
//!
//! Only opaque task IDs, bounded attempts, state transitions and timestamps are
//! stored. Objectives, prompts, model outputs, secrets and tool payloads are excluded.

#![forbid(unsafe_code)]

use capri_application::agent_orchestration::{
    TaskAuditFailure, TaskAuditSink, TaskStateTransitionEvent,
};
use capri_domain::tasks::{TaskId, TaskState};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use sha2::{Digest, Sha256};
use std::fmt::Write as _;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

const SCHEMA_V1_CHECKSUM: &str = "98108c92740109a8682256525808c384fcb5c096cccde590230c0e1a37dd7468";

const MIGRATIONS_TABLE_SQL: &str = "
CREATE TABLE IF NOT EXISTS capri_task_audit_migrations (
    version INTEGER NOT NULL PRIMARY KEY,
    checksum TEXT NOT NULL
);
";

const MIGRATION_V1_SQL: &str = "
CREATE TABLE task_state_audit_events (
    run_id TEXT NOT NULL CHECK (length(run_id) BETWEEN 1 AND 96),
    sequence INTEGER NOT NULL CHECK (sequence > 0),
    timestamp_unix_ms INTEGER NOT NULL CHECK (timestamp_unix_ms > 0),
    task_id TEXT NOT NULL CHECK (length(task_id) BETWEEN 1 AND 96),
    from_state TEXT CHECK (from_state IS NULL OR from_state IN (
        'queued', 'ready', 'running', 'waiting_approval', 'cancelling',
        'succeeded', 'failed', 'cancelled', 'timed_out', 'blocked', 'outcome_unknown'
    )),
    to_state TEXT NOT NULL CHECK (to_state IN (
        'queued', 'ready', 'running', 'waiting_approval', 'cancelling',
        'succeeded', 'failed', 'cancelled', 'timed_out', 'blocked', 'outcome_unknown'
    )),
    attempts INTEGER NOT NULL CHECK (attempts BETWEEN 0 AND 100),
    model_tokens_used INTEGER NOT NULL CHECK (model_tokens_used BETWEEN 0 AND 65536),
    PRIMARY KEY (run_id, sequence)
) WITHOUT ROWID;
CREATE INDEX task_state_audit_events_by_task
    ON task_state_audit_events(run_id, task_id, sequence);
CREATE INDEX task_state_audit_events_by_time
    ON task_state_audit_events(run_id, timestamp_unix_ms, sequence);
";

fn migration_checksum(sql: &str) -> String {
    let digest = Sha256::digest(sql.as_bytes());
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

fn validate_run_id(run_id: &str) -> Result<(), TaskAuditFailure> {
    if run_id.is_empty()
        || run_id.len() > 96
        || !run_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
    {
        return Err(TaskAuditFailure::CorruptData);
    }
    Ok(())
}

#[derive(Debug)]
pub struct SqliteTaskAuditSink {
    connection: Mutex<Connection>,
}

impl SqliteTaskAuditSink {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, TaskAuditFailure> {
        let connection = Connection::open(path).map_err(|_| TaskAuditFailure::Unavailable)?;
        Self::new(connection)
    }

    pub fn new(connection: Connection) -> Result<Self, TaskAuditFailure> {
        connection
            .busy_timeout(Duration::from_secs(5))
            .map_err(|_| TaskAuditFailure::Unavailable)?;
        let sink = Self {
            connection: Mutex::new(connection),
        };
        sink.initialize_schema()?;
        Ok(sink)
    }

    fn initialize_schema(&self) -> Result<(), TaskAuditFailure> {
        if migration_checksum(MIGRATION_V1_SQL) != SCHEMA_V1_CHECKSUM {
            return Err(TaskAuditFailure::CorruptData);
        }
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| TaskAuditFailure::Unavailable)?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| TaskAuditFailure::Unavailable)?;
        transaction
            .execute_batch(MIGRATIONS_TABLE_SQL)
            .map_err(|_| TaskAuditFailure::Unavailable)?;
        let version: i64 = transaction
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM capri_task_audit_migrations",
                [],
                |row| row.get(0),
            )
            .map_err(|_| TaskAuditFailure::CorruptData)?;

        match version {
            0 => {
                let table_exists: bool = transaction
                    .query_row(
                        "SELECT EXISTS(
                            SELECT 1 FROM sqlite_master
                            WHERE type='table' AND name='task_state_audit_events'
                        )",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| TaskAuditFailure::CorruptData)?;
                if table_exists {
                    return Err(TaskAuditFailure::CorruptData);
                }
                transaction
                    .execute_batch(MIGRATION_V1_SQL)
                    .map_err(|_| TaskAuditFailure::Unavailable)?;
                transaction
                    .execute(
                        "INSERT INTO capri_task_audit_migrations(version, checksum)
                         VALUES (1, ?1)",
                        [SCHEMA_V1_CHECKSUM],
                    )
                    .map_err(|_| TaskAuditFailure::Unavailable)?;
            }
            1 => {
                let checksum: String = transaction
                    .query_row(
                        "SELECT checksum FROM capri_task_audit_migrations WHERE version=1",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| TaskAuditFailure::CorruptData)?;
                let table_exists: bool = transaction
                    .query_row(
                        "SELECT EXISTS(
                            SELECT 1 FROM sqlite_master
                            WHERE type='table' AND name='task_state_audit_events'
                        )",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| TaskAuditFailure::CorruptData)?;
                if checksum != SCHEMA_V1_CHECKSUM || !table_exists {
                    return Err(TaskAuditFailure::CorruptData);
                }
            }
            _ => return Err(TaskAuditFailure::CorruptData),
        }
        transaction
            .commit()
            .map_err(|_| TaskAuditFailure::Unavailable)
    }

    pub fn load_events(
        &self,
        run_id: &str,
    ) -> Result<Vec<TaskStateTransitionEvent>, TaskAuditFailure> {
        validate_run_id(run_id)?;
        let connection = self
            .connection
            .lock()
            .map_err(|_| TaskAuditFailure::Unavailable)?;
        let mut statement = connection
            .prepare(
                "SELECT sequence, timestamp_unix_ms, task_id, from_state, to_state, attempts, model_tokens_used
                 FROM task_state_audit_events
                 WHERE run_id=?1 ORDER BY sequence",
            )
            .map_err(|_| TaskAuditFailure::Unavailable)?;
        let rows = statement
            .query_map([run_id], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, i64>(5)?,
                    row.get::<_, i64>(6)?,
                ))
            })
            .map_err(|_| TaskAuditFailure::Unavailable)?;

        let mut events = Vec::new();
        for row in rows {
            let (sequence, timestamp, task_id, from_state, to_state, attempts, model_tokens_used) =
                row.map_err(|_| TaskAuditFailure::CorruptData)?;
            events.push(TaskStateTransitionEvent {
                sequence: u64::try_from(sequence).map_err(|_| TaskAuditFailure::CorruptData)?,
                timestamp_unix_ms: timestamp,
                task_id: TaskId::new(task_id).map_err(|_| TaskAuditFailure::CorruptData)?,
                from_state: from_state.as_deref().map(parse_state).transpose()?,
                to_state: parse_state(&to_state)?,
                attempts: u16::try_from(attempts).map_err(|_| TaskAuditFailure::CorruptData)?,
                model_tokens_used: u32::try_from(model_tokens_used)
                    .map_err(|_| TaskAuditFailure::CorruptData)?,
            });
        }

        let mut previous_tokens = 0_u32;
        for (index, event) in events.iter().enumerate() {
            let expected = u64::try_from(index + 1).map_err(|_| TaskAuditFailure::CorruptData)?;
            if event.sequence != expected
                || event.model_tokens_used < previous_tokens
                || event.model_tokens_used > capri_domain::tasks::HARD_MAX_MODEL_TOKENS
            {
                return Err(TaskAuditFailure::CorruptData);
            }
            previous_tokens = event.model_tokens_used;
        }
        Ok(events)
    }
}

impl TaskAuditSink for SqliteTaskAuditSink {
    fn append_events(
        &self,
        run_id: &str,
        events: &[TaskStateTransitionEvent],
    ) -> Result<(), TaskAuditFailure> {
        validate_run_id(run_id)?;
        if events.is_empty() {
            return Ok(());
        }

        let mut connection = self
            .connection
            .lock()
            .map_err(|_| TaskAuditFailure::Unavailable)?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| TaskAuditFailure::Unavailable)?;
        let previous: (i64, i64) = transaction
            .query_row(
                "SELECT COALESCE(MAX(sequence), 0), COALESCE(MAX(model_tokens_used), 0)
                 FROM task_state_audit_events WHERE run_id=?1",
                [run_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(|_| TaskAuditFailure::Unavailable)?;
        let mut expected = u64::try_from(previous.0)
            .map_err(|_| TaskAuditFailure::CorruptData)?
            .checked_add(1)
            .ok_or(TaskAuditFailure::CorruptData)?;
        let mut last_model_tokens_used =
            u32::try_from(previous.1).map_err(|_| TaskAuditFailure::CorruptData)?;

        for event in events {
            if event.timestamp_unix_ms <= 0
                || event.attempts > 100
                || event.model_tokens_used > capri_domain::tasks::HARD_MAX_MODEL_TOKENS
            {
                return Err(TaskAuditFailure::CorruptData);
            }
            let sequence =
                i64::try_from(event.sequence).map_err(|_| TaskAuditFailure::CorruptData)?;
            if event.sequence < expected {
                // A client may retry after a commit succeeded but its response
                // was lost. Treat an exact duplicate as an idempotent success.
                let stored: Option<(i64, String, Option<String>, String, i64, i64)> = transaction
                    .query_row(
                        "SELECT timestamp_unix_ms, task_id, from_state, to_state, attempts, model_tokens_used
                         FROM task_state_audit_events WHERE run_id=?1 AND sequence=?2",
                        params![run_id, sequence],
                        |row| {
                            Ok((
                                row.get(0)?,
                                row.get(1)?,
                                row.get(2)?,
                                row.get(3)?,
                                row.get(4)?,
                                row.get(5)?,
                            ))
                        },
                    )
                    .optional()
                    .map_err(|_| TaskAuditFailure::Unavailable)?;
                let expected_row = (
                    event.timestamp_unix_ms,
                    event.task_id.as_str().to_owned(),
                    event.from_state.map(state_text).map(str::to_owned),
                    state_text(event.to_state).to_owned(),
                    i64::from(event.attempts),
                    i64::from(event.model_tokens_used),
                );
                if stored.as_ref() != Some(&expected_row) {
                    return Err(TaskAuditFailure::StaleSequence);
                }
                continue;
            }
            if event.sequence != expected {
                return Err(TaskAuditFailure::StaleSequence);
            }
            if event.model_tokens_used < last_model_tokens_used {
                return Err(TaskAuditFailure::CorruptData);
            }
            transaction
                .execute(
                    "INSERT INTO task_state_audit_events(
                        run_id, sequence, timestamp_unix_ms, task_id,
                        from_state, to_state, attempts, model_tokens_used
                    ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    params![
                        run_id,
                        sequence,
                        event.timestamp_unix_ms,
                        event.task_id.as_str(),
                        event.from_state.map(state_text),
                        state_text(event.to_state),
                        i64::from(event.attempts),
                        i64::from(event.model_tokens_used),
                    ],
                )
                .map_err(|_| TaskAuditFailure::Unavailable)?;
            last_model_tokens_used = event.model_tokens_used;
            expected = expected
                .checked_add(1)
                .ok_or(TaskAuditFailure::CorruptData)?;
        }

        transaction
            .commit()
            .map_err(|_| TaskAuditFailure::Unavailable)
    }

    fn load_events_after(
        &self,
        run_id: &str,
        sequence: u64,
    ) -> Result<Vec<TaskStateTransitionEvent>, TaskAuditFailure> {
        Ok(self
            .load_events(run_id)?
            .into_iter()
            .filter(|event| event.sequence > sequence)
            .collect())
    }

    fn latest_sequence(&self, run_id: &str) -> Result<u64, TaskAuditFailure> {
        Ok(self
            .load_events(run_id)?
            .last()
            .map_or(0, |event| event.sequence))
    }
}

fn state_text(state: TaskState) -> &'static str {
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

fn parse_state(value: &str) -> Result<TaskState, TaskAuditFailure> {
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
        _ => Err(TaskAuditFailure::CorruptData),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    fn event(
        sequence: u64,
        from_state: Option<TaskState>,
        to_state: TaskState,
    ) -> TaskStateTransitionEvent {
        TaskStateTransitionEvent {
            sequence,
            timestamp_unix_ms: 1_800_000_000_000 + i64::try_from(sequence).unwrap(),
            task_id: TaskId::new("task-0001").unwrap(),
            from_state,
            to_state,
            attempts: if sequence > 2 { 1 } else { 0 },
            model_tokens_used: if sequence > 2 { 64 } else { 0 },
        }
    }

    #[test]
    fn audit_batches_are_atomic_monotonic_and_reconstructable() {
        let store = SqliteTaskAuditSink::new(Connection::open_in_memory().unwrap()).unwrap();
        let first = vec![
            event(1, None, TaskState::Queued),
            event(2, Some(TaskState::Queued), TaskState::Ready),
        ];
        store.append_events("run-0001", &first).unwrap();
        let second = vec![
            event(3, Some(TaskState::Ready), TaskState::Running),
            event(4, Some(TaskState::Running), TaskState::Succeeded),
        ];
        store.append_events("run-0001", &second).unwrap();
        let loaded = store.load_events("run-0001").unwrap();
        assert_eq!(loaded, [first, second].concat());
        assert_eq!(
            store.append_events("run-0001", &[event(4, None, TaskState::Queued)]),
            Err(TaskAuditFailure::StaleSequence)
        );
        assert_eq!(store.load_events("missing-run").unwrap(), Vec::new());
    }

    #[test]
    fn audit_history_survives_database_reopen() {
        use std::time::{SystemTime, UNIX_EPOCH};

        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "capri-task-audit-{}-{unique}.sqlite3",
            std::process::id()
        ));
        let expected = vec![
            event(1, None, TaskState::Queued),
            event(2, Some(TaskState::Queued), TaskState::Ready),
        ];
        {
            let sink = SqliteTaskAuditSink::open(&path).unwrap();
            sink.append_events("run-0001", &expected).unwrap();
        }
        {
            let reopened = SqliteTaskAuditSink::open(&path).unwrap();
            assert_eq!(reopened.load_events("run-0001").unwrap(), expected);
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn scheduler_event_journal_round_trips_through_durable_audit_store() {
        use capri_application::agent_orchestration::TaskScheduler;
        use capri_domain::tasks::{TaskBudget, TaskDefinition, TaskGraph};

        let graph = TaskGraph::new(vec![
            TaskDefinition::new(
                TaskId::new("task-a").unwrap(),
                None,
                Vec::new(),
                "perform a bounded operation",
                Default::default(),
            )
            .unwrap(),
        ])
        .unwrap();
        let budget = TaskBudget::new(1, 1, 4, 30_000, 16_384, 32_768).unwrap();
        let mut scheduler = TaskScheduler::new(graph, budget).unwrap();
        scheduler.refresh_ready();
        scheduler
            .start_task(&TaskId::new("task-a").unwrap())
            .unwrap();
        scheduler
            .finish_task(&TaskId::new("task-a").unwrap(), TaskState::Succeeded)
            .unwrap();

        let store = SqliteTaskAuditSink::new(Connection::open_in_memory().unwrap()).unwrap();
        let persisted = scheduler
            .persist_events_after("run-scheduler-01", 0, &store)
            .unwrap();
        assert_eq!(persisted, scheduler.event_log().last().unwrap().sequence);
        assert_eq!(
            store.load_events("run-scheduler-01").unwrap(),
            scheduler.event_log()
        );
    }

    #[test]
    fn exact_replay_of_an_already_committed_batch_is_idempotent() {
        let store = SqliteTaskAuditSink::new(Connection::open_in_memory().unwrap()).unwrap();
        let batch = vec![
            event(1, None, TaskState::Queued),
            event(2, Some(TaskState::Queued), TaskState::Ready),
        ];
        store.append_events("run-0001", &batch).unwrap();
        store.append_events("run-0001", &batch).unwrap();
        assert_eq!(store.load_events("run-0001").unwrap(), batch);
    }

    #[test]
    fn audit_migration_checksum_matches_the_versioned_schema() {
        assert_eq!(migration_checksum(MIGRATION_V1_SQL), SCHEMA_V1_CHECKSUM);
    }

    #[test]
    fn orchestration_session_persists_reconstructable_history_and_checkpoint() {
        use capri_application::agent_orchestration::{OrchestrationSession, TaskCheckpointStore};
        use capri_domain::tasks::{
            RetrySafety, SideEffectState, TaskBudget, TaskDefinition, TaskGraph,
        };
        use std::collections::{BTreeMap, BTreeSet};
        use std::sync::Arc;
        use std::time::{SystemTime, UNIX_EPOCH};

        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "capri-orchestration-session-{}-{unique}.sqlite3",
            std::process::id()
        ));
        {
            let audit = Arc::new(SqliteTaskAuditSink::open(&path).unwrap());
            let checkpoints = Arc::new(
                super::super::sqlite_task_checkpoint_store::SqliteTaskCheckpointStore::open(&path)
                    .unwrap(),
            );
            let graph = TaskGraph::new(vec![
                TaskDefinition::new(
                    TaskId::new("task-a").unwrap(),
                    None,
                    Vec::new(),
                    "run a bounded operation",
                    BTreeSet::new(),
                )
                .unwrap(),
            ])
            .unwrap();
            let budget = TaskBudget::new(1, 1, 4, 30_000, 16_384, 32_768).unwrap();
            let mut session =
                OrchestrationSession::new("run-e2e-01", graph, budget, audit, checkpoints).unwrap();

            session.refresh_ready().unwrap();
            session.start_task(&TaskId::new("task-a").unwrap()).unwrap();
            assert_eq!(
                session.reserve_model_tokens(&TaskId::new("task-a").unwrap(), 512),
                Ok(512)
            );
            session
                .finish_task(&TaskId::new("task-a").unwrap(), TaskState::Succeeded)
                .unwrap();
            let effects = BTreeMap::from([(
                TaskId::new("task-a").unwrap(),
                (SideEffectState::Completed, RetrySafety::NonIdempotent),
            )]);
            assert_eq!(session.save_checkpoint(&effects), Ok(1));
        }

        {
            let audit = SqliteTaskAuditSink::open(&path).unwrap();
            let checkpoints =
                super::super::sqlite_task_checkpoint_store::SqliteTaskCheckpointStore::open(&path)
                    .unwrap();
            let events = audit.load_events("run-e2e-01").unwrap();
            let checkpoint = checkpoints.load_latest("run-e2e-01").unwrap().unwrap();
            assert_eq!(events.len(), 5);
            assert_eq!(events[0].to_state, TaskState::Queued);
            assert_eq!(events[1].to_state, TaskState::Ready);
            assert_eq!(events[2].to_state, TaskState::Running);
            assert_eq!(events[3].from_state, Some(TaskState::Running));
            assert_eq!(events[3].to_state, TaskState::Running);
            assert_eq!(events[3].model_tokens_used, 512);
            assert_eq!(events[4].to_state, TaskState::Succeeded);
            assert_eq!(events[4].model_tokens_used, 512);
            assert!(
                events
                    .windows(2)
                    .all(|pair| pair[1].sequence == pair[0].sequence + 1)
            );
            assert_eq!(checkpoint.sequence(), 1);
            assert_eq!(checkpoint.model_tokens_used(), 512);
            assert_eq!(
                checkpoint
                    .recovery_decisions(&BTreeSet::new())
                    .get(&TaskId::new("task-a").unwrap()),
                Some(&capri_domain::tasks::ResumeDecision::SkipCompleted)
            );
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn sqlite_orchestration_restore_reconciles_audit_tail_and_never_retries_unknown_effects() {
        use capri_application::agent_orchestration::{
            OrchestrationSession, TaskAuditSink, TaskCheckpointStore,
        };
        use capri_domain::tasks::{
            RetrySafety, SideEffectState, TaskBudget, TaskDefinition, TaskGraph,
        };
        use std::collections::{BTreeMap, BTreeSet};
        use std::sync::Arc;
        use std::time::{SystemTime, UNIX_EPOCH};

        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "capri-orchestration-restore-{}-{unique}.sqlite3",
            std::process::id()
        ));
        let graph = || {
            TaskGraph::new(vec![
                TaskDefinition::new(
                    TaskId::new("task-a").unwrap(),
                    None,
                    Vec::new(),
                    "recover a bounded operation",
                    BTreeSet::new(),
                )
                .unwrap(),
            ])
            .unwrap()
        };
        let budget = || TaskBudget::new(1, 1, 8, 60_000, 32_768, 65_536).unwrap();
        let initial_effects = BTreeMap::from([(
            TaskId::new("task-a").unwrap(),
            (SideEffectState::NotStarted, RetrySafety::NonIdempotent),
        )]);

        // First process: persist a Ready checkpoint, then crash after Running and
        // token accounting events have committed, but before a second checkpoint.
        {
            let audit = Arc::new(SqliteTaskAuditSink::open(&path).unwrap());
            let checkpoints = Arc::new(
                super::super::sqlite_task_checkpoint_store::SqliteTaskCheckpointStore::open(&path)
                    .unwrap(),
            );
            let mut session =
                OrchestrationSession::new("run-restart-01", graph(), budget(), audit, checkpoints)
                    .unwrap();
            assert_eq!(
                session.refresh_ready().unwrap(),
                vec![TaskId::new("task-a").unwrap()]
            );
            assert_eq!(session.save_checkpoint(&initial_effects), Ok(1));
            session.start_task(&TaskId::new("task-a").unwrap()).unwrap();
            assert_eq!(
                session.reserve_model_tokens(&TaskId::new("task-a").unwrap(), 512),
                Ok(512)
            );
        }

        // Second process: replay only the audit tail. The in-flight side effect
        // becomes OutcomeUnknown and needs an explicit human confirmation.
        {
            let audit = Arc::new(SqliteTaskAuditSink::open(&path).unwrap());
            let checkpoints = Arc::new(
                super::super::sqlite_task_checkpoint_store::SqliteTaskCheckpointStore::open(&path)
                    .unwrap(),
            );
            let mut restored = OrchestrationSession::restore(
                "run-restart-01",
                graph(),
                budget(),
                audit.clone(),
                checkpoints.clone(),
            )
            .unwrap();
            let task_id = TaskId::new("task-a").unwrap();
            assert_eq!(
                restored.scheduler().task_state(&task_id),
                Some(TaskState::OutcomeUnknown)
            );
            assert_eq!(restored.progress().model_tokens_used, 512);
            assert_eq!(restored.progress().active_tasks, 0);
            assert!(matches!(
                restored.start_task(&task_id),
                Err(capri_application::agent_orchestration::OrchestrationSessionFailure::Scheduler(
                    capri_application::agent_orchestration::OrchestrationFailure::InvalidTransition
                ))
            ));

            restored.confirm_outcome_unknown_retry(&task_id).unwrap();
            assert_eq!(
                restored.scheduler().task_state(&task_id),
                Some(TaskState::Ready)
            );
            restored.start_task(&task_id).unwrap();
            let started_effects = BTreeMap::from([(
                task_id.clone(),
                (SideEffectState::Started, RetrySafety::NonIdempotent),
            )]);
            assert_eq!(restored.save_checkpoint(&started_effects), Ok(2));
            assert_eq!(restored.progress().model_tokens_used, 512);
        }

        // Third process: checkpoint graph fingerprint, audit sequence and tokens
        // survive re-open; Started + NonIdempotent remains human-gated.
        {
            let audit = Arc::new(SqliteTaskAuditSink::open(&path).unwrap());
            let checkpoints = Arc::new(
                super::super::sqlite_task_checkpoint_store::SqliteTaskCheckpointStore::open(&path)
                    .unwrap(),
            );
            let task_id = TaskId::new("task-a").unwrap();
            let checkpoint = checkpoints.load_latest("run-restart-01").unwrap().unwrap();
            assert_eq!(checkpoint.sequence(), 2);
            assert_eq!(checkpoint.model_tokens_used(), 512);
            assert_eq!(checkpoint.graph_fingerprint(), graph().fingerprint());
            assert_eq!(
                checkpoint.audit_sequence(),
                audit.latest_sequence("run-restart-01").unwrap()
            );

            let restored = OrchestrationSession::restore(
                "run-restart-01",
                graph(),
                budget(),
                audit.clone(),
                checkpoints,
            )
            .unwrap();
            assert_eq!(
                restored.scheduler().task_state(&task_id),
                Some(TaskState::OutcomeUnknown)
            );
            assert_eq!(restored.progress().model_tokens_used, 512);
            assert_eq!(restored.progress().active_tasks, 0);

            let events = audit.load_events("run-restart-01").unwrap();
            assert!(events.len() >= 8);
            assert!(
                events
                    .windows(2)
                    .all(|pair| pair[1].sequence == pair[0].sequence + 1)
            );
            assert_eq!(events.last().unwrap().to_state, TaskState::OutcomeUnknown);
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn audit_rejects_sequence_gaps_without_partial_writes() {
        let store = SqliteTaskAuditSink::new(Connection::open_in_memory().unwrap()).unwrap();
        let bad = vec![
            event(1, None, TaskState::Queued),
            event(3, Some(TaskState::Queued), TaskState::Running),
        ];
        assert_eq!(
            store.append_events("run-0001", &bad),
            Err(TaskAuditFailure::StaleSequence)
        );
        assert_eq!(store.load_events("run-0001").unwrap(), Vec::new());
    }
}
