//! SQLite persistence for sanitized tool audit metadata.
//!
//! This store deliberately has no columns for tool input, output, target,
//! conversation text, credential material, or approval tokens.

#![forbid(unsafe_code)]

use capri_application::tools::{
    ToolAuditEvent, ToolAuditFailure, ToolAuditOutcome, ToolAuditSink, ToolPrincipal,
};
use capri_domain::tools::{ToolRisk, ToolVersion};
use rusqlite::{Connection, params};
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

const SCHEMA_V1_CHECKSUM: &str = "ab56125e76876c82b8da4c97b0db9834361dab38eb026d25fe0e26b25d874079";

const MIGRATIONS_SQL: &str = "
CREATE TABLE IF NOT EXISTS capri_tool_audit_migrations (
    version INTEGER NOT NULL PRIMARY KEY,
    checksum TEXT NOT NULL
);
";

const MIGRATION_V1_SQL: &str = "
CREATE TABLE tool_audit_events (
    event_id INTEGER PRIMARY KEY AUTOINCREMENT,
    timestamp_unix_ms INTEGER NOT NULL CHECK (timestamp_unix_ms > 0),
    tool_id TEXT NOT NULL CHECK (length(tool_id) BETWEEN 1 AND 96),
    tool_version_major INTEGER NOT NULL CHECK (tool_version_major BETWEEN 0 AND 65535),
    tool_version_minor INTEGER NOT NULL CHECK (tool_version_minor BETWEEN 0 AND 65535),
    tool_version_patch INTEGER NOT NULL CHECK (tool_version_patch BETWEEN 0 AND 65535),
    principal TEXT NOT NULL CHECK (principal IN ('system', 'human', 'model')),
    risk TEXT NOT NULL CHECK (risk IN ('read_only', 'low_risk', 'sensitive', 'destructive')),
    outcome TEXT NOT NULL CHECK (outcome IN (
        'started', 'succeeded', 'rejected', 'timed_out_outcome_unknown',
        'cancelled', 'failed', 'invalid_output', 'output_too_large'
    )),
    input_bytes INTEGER NOT NULL CHECK (input_bytes BETWEEN 0 AND 1048576),
    output_bytes INTEGER NOT NULL CHECK (output_bytes BETWEEN 0 AND 1048576),
    elapsed_ms INTEGER NOT NULL CHECK (elapsed_ms >= 0)
);
CREATE INDEX tool_audit_events_by_time
    ON tool_audit_events(timestamp_unix_ms, event_id);
CREATE INDEX tool_audit_events_by_tool
    ON tool_audit_events(tool_id, timestamp_unix_ms);
";

#[derive(Debug)]
pub struct SqliteToolAuditSink {
    connection: Mutex<Connection>,
}

impl SqliteToolAuditSink {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, ToolAuditFailure> {
        let connection = Connection::open(path).map_err(|_| ToolAuditFailure::Unavailable)?;
        Self::new(connection)
    }

    pub fn new(connection: Connection) -> Result<Self, ToolAuditFailure> {
        connection
            .busy_timeout(Duration::from_secs(5))
            .map_err(|_| ToolAuditFailure::Unavailable)?;
        let sink = Self {
            connection: Mutex::new(connection),
        };
        sink.initialize_schema()?;
        Ok(sink)
    }

    fn initialize_schema(&self) -> Result<(), ToolAuditFailure> {
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| ToolAuditFailure::Unavailable)?;
        let transaction = connection
            .transaction()
            .map_err(|_| ToolAuditFailure::Unavailable)?;
        transaction
            .execute_batch(MIGRATIONS_SQL)
            .map_err(|_| ToolAuditFailure::Unavailable)?;
        let version: i64 = transaction
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM capri_tool_audit_migrations",
                [],
                |row| row.get(0),
            )
            .map_err(|_| ToolAuditFailure::Unavailable)?;

        match version {
            0 => {
                let table_exists: bool = transaction
                    .query_row(
                        "SELECT EXISTS(
                            SELECT 1 FROM sqlite_master
                            WHERE type='table' AND name='tool_audit_events'
                        )",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| ToolAuditFailure::Unavailable)?;
                if table_exists {
                    return Err(ToolAuditFailure::Unavailable);
                }
                transaction
                    .execute_batch(MIGRATION_V1_SQL)
                    .map_err(|_| ToolAuditFailure::Unavailable)?;
                transaction
                    .execute(
                        "INSERT INTO capri_tool_audit_migrations(version, checksum) VALUES (1, ?1)",
                        [SCHEMA_V1_CHECKSUM],
                    )
                    .map_err(|_| ToolAuditFailure::Unavailable)?;
            }
            1 => {
                let checksum: String = transaction
                    .query_row(
                        "SELECT checksum FROM capri_tool_audit_migrations WHERE version=1",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| ToolAuditFailure::Unavailable)?;
                if checksum != SCHEMA_V1_CHECKSUM {
                    return Err(ToolAuditFailure::Unavailable);
                }
                let table_exists: bool = transaction
                    .query_row(
                        "SELECT EXISTS(
                            SELECT 1 FROM sqlite_master
                            WHERE type='table' AND name='tool_audit_events'
                        )",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| ToolAuditFailure::Unavailable)?;
                if !table_exists {
                    return Err(ToolAuditFailure::Unavailable);
                }
            }
            _ => return Err(ToolAuditFailure::Unavailable),
        }

        transaction
            .commit()
            .map_err(|_| ToolAuditFailure::Unavailable)
    }
}

impl ToolAuditSink for SqliteToolAuditSink {
    fn record(&self, event: ToolAuditEvent) -> Result<(), ToolAuditFailure> {
        if event.timestamp_unix_ms <= 0
            || event.tool_id.is_empty()
            || event.tool_id.len() > 96
            || !event.tool_id.as_bytes()[0].is_ascii_lowercase()
            || !event
                .tool_id
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        {
            return Err(ToolAuditFailure::Unavailable);
        }

        let input_bytes =
            i64::try_from(event.input_bytes).map_err(|_| ToolAuditFailure::Unavailable)?;
        let output_bytes =
            i64::try_from(event.output_bytes).map_err(|_| ToolAuditFailure::Unavailable)?;
        let elapsed_ms =
            i64::try_from(event.elapsed_ms).map_err(|_| ToolAuditFailure::Unavailable)?;
        if input_bytes > 1_048_576 || output_bytes > 1_048_576 {
            return Err(ToolAuditFailure::Unavailable);
        }

        let (major, minor, patch) = version_parts(event.version);
        let principal = principal_text(event.principal);
        let risk = risk_text(event.risk);
        let outcome = outcome_text(event.outcome);

        let connection = self
            .connection
            .lock()
            .map_err(|_| ToolAuditFailure::Unavailable)?;
        connection
            .execute(
                "INSERT INTO tool_audit_events (
                    timestamp_unix_ms, tool_id,
                    tool_version_major, tool_version_minor, tool_version_patch,
                    principal, risk, outcome, input_bytes, output_bytes, elapsed_ms
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    event.timestamp_unix_ms,
                    event.tool_id,
                    major,
                    minor,
                    patch,
                    principal,
                    risk,
                    outcome,
                    input_bytes,
                    output_bytes,
                    elapsed_ms
                ],
            )
            .map_err(|_| ToolAuditFailure::Unavailable)?;
        Ok(())
    }
}

fn version_parts(version: ToolVersion) -> (i64, i64, i64) {
    (
        i64::from(version.major()),
        i64::from(version.minor()),
        i64::from(version.patch()),
    )
}

fn principal_text(principal: ToolPrincipal) -> &'static str {
    match principal {
        ToolPrincipal::System => "system",
        ToolPrincipal::Human => "human",
        ToolPrincipal::Model => "model",
    }
}

fn risk_text(risk: ToolRisk) -> &'static str {
    match risk {
        ToolRisk::ReadOnly => "read_only",
        ToolRisk::LowRisk => "low_risk",
        ToolRisk::Sensitive => "sensitive",
        ToolRisk::Destructive => "destructive",
    }
}

fn outcome_text(outcome: ToolAuditOutcome) -> &'static str {
    match outcome {
        ToolAuditOutcome::Started => "started",
        ToolAuditOutcome::Succeeded => "succeeded",
        ToolAuditOutcome::Rejected => "rejected",
        ToolAuditOutcome::TimedOutOutcomeUnknown => "timed_out_outcome_unknown",
        ToolAuditOutcome::Cancelled => "cancelled",
        ToolAuditOutcome::Failed => "failed",
        ToolAuditOutcome::InvalidOutput => "invalid_output",
        ToolAuditOutcome::OutputTooLarge => "output_too_large",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    fn event() -> ToolAuditEvent {
        ToolAuditEvent {
            timestamp_unix_ms: 1_800_000_000_000,
            tool_id: "read-workspace".to_owned(),
            version: ToolVersion::new(1, 2, 3),
            principal: ToolPrincipal::Model,
            risk: ToolRisk::ReadOnly,
            outcome: ToolAuditOutcome::Succeeded,
            input_bytes: 128,
            output_bytes: 64,
            elapsed_ms: 9,
        }
    }

    #[test]
    fn audit_sink_persists_metadata_only_and_reopens_schema() {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "capri-tool-audit-{}-{timestamp}.sqlite3",
            std::process::id()
        ));

        {
            let sink = SqliteToolAuditSink::open(&path).unwrap();
            sink.record(event()).unwrap();
        }

        {
            let sink = SqliteToolAuditSink::open(&path).unwrap();
            let connection = sink.connection.lock().unwrap();
            let count: i64 = connection
                .query_row("SELECT COUNT(*) FROM tool_audit_events", [], |row| {
                    row.get(0)
                })
                .unwrap();
            assert_eq!(count, 1);

            let mut columns: Vec<String> = {
                let mut statement = connection
                    .prepare("PRAGMA table_info(tool_audit_events)")
                    .unwrap();
                statement
                    .query_map([], |row| row.get::<_, String>(1))
                    .unwrap()
                    .map(Result::unwrap)
                    .collect()
            };
            columns.sort();
            assert_eq!(
                columns,
                vec![
                    "elapsed_ms",
                    "event_id",
                    "input_bytes",
                    "outcome",
                    "output_bytes",
                    "principal",
                    "risk",
                    "timestamp_unix_ms",
                    "tool_id",
                    "tool_version_major",
                    "tool_version_minor",
                    "tool_version_patch",
                ]
            );

            let persisted: (String, i64, i64) = connection
                .query_row(
                    "SELECT tool_id, input_bytes, output_bytes FROM tool_audit_events",
                    [],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )
                .unwrap();
            assert_eq!(persisted, ("read-workspace".to_owned(), 128, 64));
        }

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn audit_sink_rejects_noncanonical_tool_ids() {
        let sink = SqliteToolAuditSink::new(Connection::open_in_memory().unwrap()).unwrap();
        let mut invalid = event();
        invalid.tool_id = "../delete".to_owned();
        assert_eq!(sink.record(invalid), Err(ToolAuditFailure::Unavailable));
    }

    #[test]
    fn audit_sink_rejects_unbounded_metadata() {
        let sink = SqliteToolAuditSink::new(Connection::open_in_memory().unwrap()).unwrap();
        let mut invalid = event();
        invalid.input_bytes = usize::MAX;
        assert_eq!(sink.record(invalid), Err(ToolAuditFailure::Unavailable));
    }
}
