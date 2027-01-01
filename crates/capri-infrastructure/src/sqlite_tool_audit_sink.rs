//! SQLite persistence for sanitized tool audit metadata.
//!
//! This store deliberately has no columns for tool input, output, target,
//! conversation text, credential material, or approval tokens.

#![forbid(unsafe_code)]

use capri_application::computer_use::{OcrFallbackAuditFailure, OcrFallbackAuditPort};
use capri_application::tools::{
    ToolAuditEvent, ToolAuditFailure, ToolAuditOutcome, ToolAuditSink, ToolPrincipal,
};
use capri_domain::computer_use::OcrFallbackAuditEvent;
use capri_domain::tools::{ToolRisk, ToolVersion};
use rusqlite::{Connection, params};
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

const SCHEMA_V1_CHECKSUM: &str = "ab56125e76876c82b8da4c97b0db9834361dab38eb026d25fe0e26b25d874079";
const SCHEMA_V2_CHECKSUM: &str = "58cd5da3650241ae2f2247c409dfaf6d5acaedefc6f8a44320088bdb1361dbed";
const SCHEMA_V3_CHECKSUM: &str = "539a4caf30281560d75960fe5084b90887f779099f876c400a68f84c44f0b236";

const MIGRATIONS_SQL: &str = "
CREATE TABLE IF NOT EXISTS capri_tool_audit_migrations (
    version INTEGER NOT NULL PRIMARY KEY,
    checksum TEXT NOT NULL
);
";

// V2 adds the Agent principal while preserving every existing audit row and event ID.
const MIGRATION_V2_SQL: &str = r#"CREATE TABLE tool_audit_events_v2 (
    event_id INTEGER PRIMARY KEY AUTOINCREMENT,
    timestamp_unix_ms INTEGER NOT NULL CHECK (timestamp_unix_ms > 0),
    tool_id TEXT NOT NULL CHECK (length(tool_id) BETWEEN 1 AND 96),
    tool_version_major INTEGER NOT NULL CHECK (tool_version_major BETWEEN 0 AND 65535),
    tool_version_minor INTEGER NOT NULL CHECK (tool_version_minor BETWEEN 0 AND 65535),
    tool_version_patch INTEGER NOT NULL CHECK (tool_version_patch BETWEEN 0 AND 65535),
    principal TEXT NOT NULL CHECK (principal IN ('system', 'human', 'model', 'agent')),
    risk TEXT NOT NULL CHECK (risk IN ('read_only', 'low_risk', 'sensitive', 'destructive')),
    outcome TEXT NOT NULL CHECK (outcome IN (
        'started', 'succeeded', 'rejected', 'timed_out_outcome_unknown',
        'cancelled', 'failed', 'invalid_output', 'output_too_large'
    )),
    input_bytes INTEGER NOT NULL CHECK (input_bytes BETWEEN 0 AND 1048576),
    output_bytes INTEGER NOT NULL CHECK (output_bytes BETWEEN 0 AND 1048576),
    elapsed_ms INTEGER NOT NULL CHECK (elapsed_ms >= 0)
);
INSERT INTO tool_audit_events_v2 (
    event_id, timestamp_unix_ms, tool_id,
    tool_version_major, tool_version_minor, tool_version_patch,
    principal, risk, outcome, input_bytes, output_bytes, elapsed_ms
)
SELECT
    event_id, timestamp_unix_ms, tool_id,
    tool_version_major, tool_version_minor, tool_version_patch,
    principal, risk, outcome, input_bytes, output_bytes, elapsed_ms
FROM tool_audit_events;
DROP TABLE tool_audit_events;
ALTER TABLE tool_audit_events_v2 RENAME TO tool_audit_events;
CREATE INDEX tool_audit_events_by_time
    ON tool_audit_events(timestamp_unix_ms, event_id);
CREATE INDEX tool_audit_events_by_tool
    ON tool_audit_events(tool_id, timestamp_unix_ms);"#;

const MIGRATION_V3_SQL: &str = r#"CREATE TABLE ocr_fallback_audit_events (
    event_id INTEGER PRIMARY KEY AUTOINCREMENT,
    timestamp_unix_ms INTEGER NOT NULL CHECK (timestamp_unix_ms > 0),
    target_id TEXT NOT NULL CHECK (length(target_id) BETWEEN 1 AND 64),
    region_x INTEGER NOT NULL CHECK (region_x BETWEEN 0 AND 65535),
    region_y INTEGER NOT NULL CHECK (region_y BETWEEN 0 AND 65535),
    region_width INTEGER NOT NULL CHECK (region_width BETWEEN 1 AND 4096),
    region_height INTEGER NOT NULL CHECK (region_height BETWEEN 1 AND 4096),
    reason_code TEXT NOT NULL CHECK (reason_code IN (
        'requested_role_not_exposed', 'requested_name_not_exposed'
    )),
    reason_detail TEXT NOT NULL CHECK (length(reason_detail) BETWEEN 1 AND 64),
    uia_visited_nodes INTEGER NOT NULL CHECK (uia_visited_nodes BETWEEN 0 AND 1024)
);
CREATE INDEX ocr_fallback_audit_events_by_time
    ON ocr_fallback_audit_events(timestamp_unix_ms, event_id);
CREATE INDEX ocr_fallback_audit_events_by_target
    ON ocr_fallback_audit_events(target_id, timestamp_unix_ms);"#;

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

fn apply_v2_migration(transaction: &rusqlite::Transaction<'_>) -> Result<(), ToolAuditFailure> {
    transaction
        .execute_batch(MIGRATION_V2_SQL)
        .map_err(|_| ToolAuditFailure::Unavailable)?;
    transaction
        .execute(
            "INSERT INTO capri_tool_audit_migrations(version, checksum) VALUES (2, ?1)",
            [SCHEMA_V2_CHECKSUM],
        )
        .map_err(|_| ToolAuditFailure::Unavailable)?;
    Ok(())
}

fn apply_v3_migration(transaction: &rusqlite::Transaction<'_>) -> Result<(), ToolAuditFailure> {
    transaction
        .execute_batch(MIGRATION_V3_SQL)
        .map_err(|_| ToolAuditFailure::Unavailable)?;
    transaction
        .execute(
            "INSERT INTO capri_tool_audit_migrations(version, checksum) VALUES (3, ?1)",
            [SCHEMA_V3_CHECKSUM],
        )
        .map_err(|_| ToolAuditFailure::Unavailable)?;
    Ok(())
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
                apply_v2_migration(&transaction)?;
                apply_v3_migration(&transaction)?;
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
                apply_v2_migration(&transaction)?;
                apply_v3_migration(&transaction)?;
            }
            2 => {
                let checksums: (String, String) = transaction
                    .query_row(
                        "SELECT
                            (SELECT checksum FROM capri_tool_audit_migrations WHERE version=1),
                            (SELECT checksum FROM capri_tool_audit_migrations WHERE version=2)",
                        [],
                        |row| Ok((row.get(0)?, row.get(1)?)),
                    )
                    .map_err(|_| ToolAuditFailure::Unavailable)?;
                if checksums != (SCHEMA_V1_CHECKSUM.to_owned(), SCHEMA_V2_CHECKSUM.to_owned()) {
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
                apply_v3_migration(&transaction)?;
            }
            3 => {
                let checksums: (String, String, String) = transaction
                    .query_row(
                        "SELECT
                            (SELECT checksum FROM capri_tool_audit_migrations WHERE version=1),
                            (SELECT checksum FROM capri_tool_audit_migrations WHERE version=2),
                            (SELECT checksum FROM capri_tool_audit_migrations WHERE version=3)",
                        [],
                        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                    )
                    .map_err(|_| ToolAuditFailure::Unavailable)?;
                if checksums
                    != (
                        SCHEMA_V1_CHECKSUM.to_owned(),
                        SCHEMA_V2_CHECKSUM.to_owned(),
                        SCHEMA_V3_CHECKSUM.to_owned(),
                    )
                {
                    return Err(ToolAuditFailure::Unavailable);
                }
                for table in ["tool_audit_events", "ocr_fallback_audit_events"] {
                    let table_exists: bool = transaction
                        .query_row(
                            "SELECT EXISTS(
                                SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1
                            )",
                            [table],
                            |row| row.get(0),
                        )
                        .map_err(|_| ToolAuditFailure::Unavailable)?;
                    if !table_exists {
                        return Err(ToolAuditFailure::Unavailable);
                    }
                }
            }
            _ => return Err(ToolAuditFailure::Unavailable),
        }

        transaction
            .commit()
            .map_err(|_| ToolAuditFailure::Unavailable)
    }
}

impl OcrFallbackAuditPort for SqliteToolAuditSink {
    fn record(&self, event: OcrFallbackAuditEvent) -> Result<(), OcrFallbackAuditFailure> {
        let reason_code = event.reason.audit_code();
        let reason_detail = event.reason.audit_detail();
        if event.timestamp_unix_ms <= 0
            || event.target_id.as_str().is_empty()
            || event.target_id.as_str().len() > 64
            || !event
                .target_id
                .as_str()
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            || event.region.width == 0
            || event.region.height == 0
            || event.region.width > 4_096
            || event.region.height > 4_096
            || u64::from(event.region.width) * u64::from(event.region.height) > 2_000_000
            || event.uia_visited_nodes > 1_024
            || reason_detail.is_empty()
            || reason_detail.len() > 64
            || !reason_detail
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
        {
            return Err(OcrFallbackAuditFailure::Unavailable);
        }

        let connection = self
            .connection
            .lock()
            .map_err(|_| OcrFallbackAuditFailure::Unavailable)?;
        connection
            .execute(
                "INSERT INTO ocr_fallback_audit_events (
                    timestamp_unix_ms, target_id, region_x, region_y,
                    region_width, region_height, reason_code, reason_detail,
                    uia_visited_nodes
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    event.timestamp_unix_ms,
                    event.target_id.as_str(),
                    i64::from(event.region.x),
                    i64::from(event.region.y),
                    i64::from(event.region.width),
                    i64::from(event.region.height),
                    reason_code,
                    reason_detail,
                    i64::try_from(event.uia_visited_nodes)
                        .map_err(|_| OcrFallbackAuditFailure::Unavailable)?,
                ],
            )
            .map_err(|_| OcrFallbackAuditFailure::Unavailable)?;
        Ok(())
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
        ToolPrincipal::Agent => "agent",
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
    fn v1_audit_database_migrates_to_agent_principal_without_losing_history() {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch(MIGRATIONS_SQL).unwrap();
        connection.execute_batch(MIGRATION_V1_SQL).unwrap();
        connection
            .execute(
                "INSERT INTO capri_tool_audit_migrations(version, checksum) VALUES (1, ?1)",
                [SCHEMA_V1_CHECKSUM],
            )
            .unwrap();
        let original = event();
        connection
            .execute(
                "INSERT INTO tool_audit_events (
                    timestamp_unix_ms, tool_id,
                    tool_version_major, tool_version_minor, tool_version_patch,
                    principal, risk, outcome, input_bytes, output_bytes, elapsed_ms
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                rusqlite::params![
                    original.timestamp_unix_ms,
                    original.tool_id,
                    i64::from(original.version.major()),
                    i64::from(original.version.minor()),
                    i64::from(original.version.patch()),
                    "model",
                    "read_only",
                    "succeeded",
                    128_i64,
                    64_i64,
                    9_i64
                ],
            )
            .unwrap();

        let sink = SqliteToolAuditSink::new(connection).unwrap();
        let mut agent_event = event();
        agent_event.principal = ToolPrincipal::Agent;
        sink.record(agent_event).unwrap();

        let connection = sink.connection.lock().unwrap();
        let rows: Vec<(i64, String)> = {
            let mut statement = connection
                .prepare("SELECT event_id, principal FROM tool_audit_events ORDER BY event_id")
                .unwrap();
            statement
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
                .unwrap()
                .map(Result::unwrap)
                .collect()
        };
        assert_eq!(rows, vec![(1, "model".to_owned()), (2, "agent".to_owned())]);
        let migrations: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM capri_tool_audit_migrations WHERE version IN (1, 2, 3)",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(migrations, 3);
    }

    #[test]
    fn ocr_fallback_audit_persists_only_bounded_metadata_and_reopens() {
        use capri_domain::computer_use::{
            FrameRegion, OcrFallbackAuditEvent, OcrFallbackReason, UiaSemanticRole, WindowTargetId,
        };

        let sink = SqliteToolAuditSink::new(Connection::open_in_memory().unwrap()).unwrap();
        let event = OcrFallbackAuditEvent {
            timestamp_unix_ms: 1_800_000_000_000,
            target_id: WindowTargetId::new("a".repeat(64)).unwrap(),
            region: FrameRegion::new(8, 9, 100, 24),
            reason: OcrFallbackReason::RequestedRoleNotExposed(UiaSemanticRole::Text),
            uia_visited_nodes: 17,
        };
        OcrFallbackAuditPort::record(&sink, event).unwrap();

        let connection = sink.connection.lock().unwrap();
        let persisted: (i64, String, i64, i64, i64, i64, String, String, i64) = connection
            .query_row(
                "SELECT timestamp_unix_ms, target_id, region_x, region_y,
                        region_width, region_height, reason_code, reason_detail,
                        uia_visited_nodes
                 FROM ocr_fallback_audit_events",
                [],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                        row.get(6)?,
                        row.get(7)?,
                        row.get(8)?,
                    ))
                },
            )
            .unwrap();
        assert_eq!(
            persisted,
            (
                1_800_000_000_000,
                "a".repeat(64),
                8,
                9,
                100,
                24,
                "requested_role_not_exposed".to_owned(),
                "text".to_owned(),
                17,
            )
        );

        let mut columns: Vec<String> = {
            let mut statement = connection
                .prepare("PRAGMA table_info(ocr_fallback_audit_events)")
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
                "event_id",
                "reason_code",
                "reason_detail",
                "region_height",
                "region_width",
                "region_x",
                "region_y",
                "target_id",
                "timestamp_unix_ms",
                "uia_visited_nodes",
            ]
        );
        assert!(!columns.iter().any(|column| {
            column.contains("text") || column.contains("image") || column.contains("pixel")
        }));

        let migrations: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM capri_tool_audit_migrations WHERE version IN (1, 2, 3)",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(migrations, 3);
    }

    #[test]
    fn ocr_fallback_audit_rejects_unbounded_reason_metadata() {
        use capri_domain::computer_use::{
            FrameRegion, OcrFallbackAuditEvent, OcrFallbackReason, WindowTargetId,
        };

        let sink = SqliteToolAuditSink::new(Connection::open_in_memory().unwrap()).unwrap();
        let event = OcrFallbackAuditEvent {
            timestamp_unix_ms: 1_800_000_000_000,
            target_id: WindowTargetId::new("window-1").unwrap(),
            region: FrameRegion::new(0, 0, 4_097, 1),
            reason: OcrFallbackReason::RequestedNameNotExposed {
                node_id: "n0".to_owned(),
            },
            uia_visited_nodes: 1,
        };
        assert_eq!(
            OcrFallbackAuditPort::record(&sink, event),
            Err(OcrFallbackAuditFailure::Unavailable)
        );
    }

    #[test]
    fn v2_audit_database_migrates_to_ocr_fallback_metadata_without_losing_tool_events() {
        let mut connection = Connection::open_in_memory().unwrap();
        connection.execute_batch(MIGRATIONS_SQL).unwrap();
        connection.execute_batch(MIGRATION_V1_SQL).unwrap();
        connection
            .execute(
                "INSERT INTO capri_tool_audit_migrations(version, checksum) VALUES (1, ?1)",
                [SCHEMA_V1_CHECKSUM],
            )
            .unwrap();
        let original = event();
        connection
            .execute(
                "INSERT INTO tool_audit_events (
                    timestamp_unix_ms, tool_id,
                    tool_version_major, tool_version_minor, tool_version_patch,
                    principal, risk, outcome, input_bytes, output_bytes, elapsed_ms
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                rusqlite::params![
                    original.timestamp_unix_ms,
                    original.tool_id,
                    i64::from(original.version.major()),
                    i64::from(original.version.minor()),
                    i64::from(original.version.patch()),
                    "model",
                    "read_only",
                    "succeeded",
                    128_i64,
                    64_i64,
                    9_i64
                ],
            )
            .unwrap();
        {
            let transaction = connection.transaction().unwrap();
            apply_v2_migration(&transaction).unwrap();
            transaction.commit().unwrap();
        }

        let sink = SqliteToolAuditSink::new(connection).unwrap();
        let connection = sink.connection.lock().unwrap();
        let tool_events: i64 = connection
            .query_row("SELECT COUNT(*) FROM tool_audit_events", [], |row| {
                row.get(0)
            })
            .unwrap();
        let ocr_events: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM ocr_fallback_audit_events",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let migration_count: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM capri_tool_audit_migrations WHERE version IN (1, 2, 3)",
                [],
                |row| row.get(0),
            )
            .unwrap();

        assert_eq!(tool_events, 1);
        assert_eq!(ocr_events, 0);
        assert_eq!(migration_count, 3);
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
