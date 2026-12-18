//! SQLite repository for local conversations and messages.
//!
//! Conversation deletion is explicit and uses SQLite secure_delete as a best-effort
//! overwrite of deleted table content. This database is separate from provider-profile storage.

use capri_application::conversation::ConversationRepository;
use capri_application::provider_gateway::RepositoryFailure;
use capri_domain::conversations::{
    Conversation, ConversationId, Message, MessageId, MessageRole, MessageStatus,
};
use rusqlite::{Connection, OptionalExtension, params};
use std::path::Path;
use std::time::Duration;

const SCHEMA_V1_CHECKSUM: &str = "6ff71ba2adec337218bccf1ac7fe0ba8417e36c265f07b0cd0d24bf80bb41c69";

const MIGRATIONS_SQL: &str = "
CREATE TABLE IF NOT EXISTS capri_conversation_migrations (
    version INTEGER NOT NULL PRIMARY KEY,
    checksum TEXT NOT NULL
);
";

const MIGRATION_V1_SQL: &str = "
CREATE TABLE conversations (
    conversation_id TEXT NOT NULL PRIMARY KEY,
    title TEXT NOT NULL,
    created_at_unix_ms INTEGER NOT NULL CHECK (created_at_unix_ms > 0),
    updated_at_unix_ms INTEGER NOT NULL CHECK (updated_at_unix_ms >= created_at_unix_ms)
);
CREATE TABLE messages (
    message_id TEXT NOT NULL PRIMARY KEY,
    conversation_id TEXT NOT NULL REFERENCES conversations(conversation_id) ON DELETE CASCADE,
    sequence INTEGER NOT NULL CHECK (sequence > 0),
    role TEXT NOT NULL CHECK (role IN ('user', 'assistant')),
    content TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('streaming', 'completed', 'cancelled', 'failed')),
    created_at_unix_ms INTEGER NOT NULL CHECK (created_at_unix_ms > 0),
    updated_at_unix_ms INTEGER NOT NULL CHECK (updated_at_unix_ms >= created_at_unix_ms),
    UNIQUE (conversation_id, sequence)
);
CREATE INDEX messages_by_conversation_sequence
    ON messages(conversation_id, sequence);
";

#[derive(Debug)]
pub struct SqliteConversationRepository {
    connection: Connection,
}

impl SqliteConversationRepository {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, RepositoryFailure> {
        let connection = Connection::open(path).map_err(|_| RepositoryFailure::Unavailable)?;
        Self::new(connection)
    }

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
            .execute_batch(MIGRATIONS_SQL)
            .map_err(|_| RepositoryFailure::WriteFailed)?;
        let version: i64 = transaction
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM capri_conversation_migrations",
                [],
                |row| row.get(0),
            )
            .map_err(|_| RepositoryFailure::CorruptData)?;

        match version {
            0 => {
                let tables_exist: bool = transaction
                    .query_row(
                        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='conversations')",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| RepositoryFailure::CorruptData)?;
                if tables_exist {
                    return Err(RepositoryFailure::CorruptData);
                }
                transaction
                    .execute_batch(MIGRATION_V1_SQL)
                    .map_err(|_| RepositoryFailure::WriteFailed)?;
                transaction
                    .execute(
                        "INSERT INTO capri_conversation_migrations(version, checksum) VALUES (1, ?1)",
                        [SCHEMA_V1_CHECKSUM],
                    )
                    .map_err(|_| RepositoryFailure::WriteFailed)?;
            }
            1 => {
                let checksum: String = transaction
                    .query_row(
                        "SELECT checksum FROM capri_conversation_migrations WHERE version=1",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| RepositoryFailure::CorruptData)?;
                if checksum != SCHEMA_V1_CHECKSUM {
                    return Err(RepositoryFailure::CorruptData);
                }
            }
            _ => return Err(RepositoryFailure::CorruptData),
        }
        transaction
            .commit()
            .map_err(|_| RepositoryFailure::WriteFailed)
    }
}

impl ConversationRepository for SqliteConversationRepository {
    fn create_conversation(
        &mut self,
        conversation: &Conversation,
    ) -> Result<(), RepositoryFailure> {
        self.connection
            .execute(
                "INSERT INTO conversations(conversation_id,title,created_at_unix_ms,updated_at_unix_ms) VALUES (?1,?2,?3,?4)",
                params![conversation.id().as_str(), conversation.title(), conversation.created_at_unix_ms(), conversation.updated_at_unix_ms()],
            )
            .map_err(map_write_error)?;
        Ok(())
    }

    fn find_conversation(
        &self,
        id: &ConversationId,
    ) -> Result<Option<Conversation>, RepositoryFailure> {
        let row = self
            .connection
            .query_row(
                "SELECT title,created_at_unix_ms,updated_at_unix_ms FROM conversations WHERE conversation_id=?1",
                [id.as_str()],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?, row.get::<_, i64>(2)?)),
            )
            .optional()
            .map_err(|_| RepositoryFailure::ReadFailed)?;
        row.map(|(title, created, updated)| {
            Conversation::restored(id.clone(), title, created, updated)
                .map_err(|_| RepositoryFailure::CorruptData)
        })
        .transpose()
    }

    fn list_conversations(&self) -> Result<Vec<Conversation>, RepositoryFailure> {
        let mut statement = self.connection
            .prepare("SELECT conversation_id,title,created_at_unix_ms,updated_at_unix_ms FROM conversations ORDER BY updated_at_unix_ms DESC, conversation_id COLLATE BINARY")
            .map_err(|_| RepositoryFailure::ReadFailed)?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                ))
            })
            .map_err(|_| RepositoryFailure::ReadFailed)?;
        let mut result = Vec::new();
        for row in rows {
            let (raw_id, title, created, updated) =
                row.map_err(|_| RepositoryFailure::ReadFailed)?;
            let id = ConversationId::new(raw_id).map_err(|_| RepositoryFailure::CorruptData)?;
            result.push(
                Conversation::restored(id, title, created, updated)
                    .map_err(|_| RepositoryFailure::CorruptData)?,
            );
        }
        Ok(result)
    }

    fn delete_conversation(&mut self, id: &ConversationId) -> Result<bool, RepositoryFailure> {
        self.connection
            .pragma_update(None, "secure_delete", true)
            .map_err(|_| RepositoryFailure::WriteFailed)?;

        let transaction = self
            .connection
            .transaction()
            .map_err(|_| RepositoryFailure::Unavailable)?;
        let has_streaming_message: bool = transaction
            .query_row(
                "SELECT EXISTS(
                    SELECT 1 FROM messages
                    WHERE conversation_id=?1 AND status='streaming'
                )",
                [id.as_str()],
                |row| row.get(0),
            )
            .map_err(|_| RepositoryFailure::ReadFailed)?;
        if has_streaming_message {
            return Err(RepositoryFailure::Conflict);
        }

        let deleted = transaction
            .execute(
                "DELETE FROM conversations WHERE conversation_id=?1",
                [id.as_str()],
            )
            .map_err(map_write_error)?;
        transaction
            .commit()
            .map_err(|_| RepositoryFailure::WriteFailed)?;
        Ok(deleted == 1)
    }

    fn rename_conversation(
        &mut self,
        conversation: &Conversation,
    ) -> Result<bool, RepositoryFailure> {
        let changed = self.connection.execute(
            "UPDATE conversations SET title=?1,updated_at_unix_ms=?2 WHERE conversation_id=?3 AND created_at_unix_ms=?4 AND updated_at_unix_ms<=?2",
            params![conversation.title(), conversation.updated_at_unix_ms(), conversation.id().as_str(), conversation.created_at_unix_ms()],
        ).map_err(map_write_error)?;
        Ok(changed == 1)
    }

    fn list_messages(
        &self,
        conversation_id: &ConversationId,
    ) -> Result<Vec<Message>, RepositoryFailure> {
        let mut statement = self.connection.prepare(
            "SELECT message_id,sequence,role,content,status,created_at_unix_ms,updated_at_unix_ms FROM messages WHERE conversation_id=?1 ORDER BY sequence ASC"
        ).map_err(|_| RepositoryFailure::ReadFailed)?;
        let rows = statement
            .query_map([conversation_id.as_str()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, i64>(5)?,
                    row.get::<_, i64>(6)?,
                ))
            })
            .map_err(|_| RepositoryFailure::ReadFailed)?;
        let mut result = Vec::new();
        for row in rows {
            let (raw_id, sequence, role, content, status, created, updated) =
                row.map_err(|_| RepositoryFailure::ReadFailed)?;
            let id = MessageId::new(raw_id).map_err(|_| RepositoryFailure::CorruptData)?;
            let sequence = u64::try_from(sequence).map_err(|_| RepositoryFailure::CorruptData)?;
            result.push(
                Message::restored(
                    id,
                    conversation_id.clone(),
                    sequence,
                    parse_role(&role)?,
                    content,
                    parse_status(&status)?,
                    created,
                    updated,
                )
                .map_err(|_| RepositoryFailure::CorruptData)?,
            );
        }
        Ok(result)
    }

    fn insert_message(&mut self, message: &Message) -> Result<(), RepositoryFailure> {
        let sequence =
            i64::try_from(message.sequence()).map_err(|_| RepositoryFailure::InvalidState)?;
        let transaction = self
            .connection
            .transaction()
            .map_err(|_| RepositoryFailure::Unavailable)?;
        transaction.execute(
            "INSERT INTO messages(message_id,conversation_id,sequence,role,content,status,created_at_unix_ms,updated_at_unix_ms) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
            params![message.id().as_str(), message.conversation_id().as_str(), sequence,
                role_text(message.role()), message.text_content(), status_text(message.status()),
                message.created_at_unix_ms(), message.updated_at_unix_ms()],
        ).map_err(map_write_error)?;
        transaction.execute(
            "UPDATE conversations SET updated_at_unix_ms=MAX(updated_at_unix_ms,?1) WHERE conversation_id=?2",
            params![message.updated_at_unix_ms(), message.conversation_id().as_str()],
        ).map_err(map_write_error)?;
        transaction
            .commit()
            .map_err(|_| RepositoryFailure::WriteFailed)
    }

    fn update_message(&mut self, message: &Message) -> Result<bool, RepositoryFailure> {
        if message.role() != MessageRole::Assistant {
            return Err(RepositoryFailure::InvalidState);
        }
        let sequence =
            i64::try_from(message.sequence()).map_err(|_| RepositoryFailure::InvalidState)?;
        let transaction = self
            .connection
            .transaction()
            .map_err(|_| RepositoryFailure::Unavailable)?;
        let changed = transaction
            .execute(
                "UPDATE messages SET content=?1,status=?2,updated_at_unix_ms=?3
             WHERE message_id=?4 AND conversation_id=?5 AND sequence=?6
             AND role='assistant' AND status='streaming' AND updated_at_unix_ms<=?3",
                params![
                    message.text_content(),
                    status_text(message.status()),
                    message.updated_at_unix_ms(),
                    message.id().as_str(),
                    message.conversation_id().as_str(),
                    sequence
                ],
            )
            .map_err(map_write_error)?;
        if changed != 1 {
            transaction
                .rollback()
                .map_err(|_| RepositoryFailure::WriteFailed)?;
            return Ok(false);
        }
        transaction.execute(
            "UPDATE conversations SET updated_at_unix_ms=MAX(updated_at_unix_ms,?1) WHERE conversation_id=?2",
            params![message.updated_at_unix_ms(), message.conversation_id().as_str()],
        ).map_err(map_write_error)?;
        transaction
            .commit()
            .map_err(|_| RepositoryFailure::WriteFailed)?;
        Ok(true)
    }

    fn recover_interrupted_messages(
        &mut self,
        timestamp_unix_ms: i64,
    ) -> Result<usize, RepositoryFailure> {
        if timestamp_unix_ms <= 0 {
            return Err(RepositoryFailure::InvalidState);
        }
        let transaction = self
            .connection
            .transaction()
            .map_err(|_| RepositoryFailure::Unavailable)?;
        let conversation_ids = {
            let mut statement = transaction
                .prepare("SELECT DISTINCT conversation_id FROM messages WHERE status='streaming'")
                .map_err(|_| RepositoryFailure::ReadFailed)?;
            let rows = statement
                .query_map([], |row| row.get::<_, String>(0))
                .map_err(|_| RepositoryFailure::ReadFailed)?;
            let mut ids = Vec::new();
            for row in rows {
                ids.push(row.map_err(|_| RepositoryFailure::ReadFailed)?);
            }
            ids
        };
        let changed = transaction.execute(
            "UPDATE messages SET status='failed',updated_at_unix_ms=MAX(updated_at_unix_ms,?1) WHERE status='streaming'",
            [timestamp_unix_ms],
        ).map_err(map_write_error)?;
        for id in conversation_ids {
            transaction.execute(
                "UPDATE conversations SET updated_at_unix_ms=MAX(updated_at_unix_ms,?1) WHERE conversation_id=?2",
                params![timestamp_unix_ms, id],
            ).map_err(map_write_error)?;
        }
        transaction
            .commit()
            .map_err(|_| RepositoryFailure::WriteFailed)?;
        Ok(changed)
    }
}

fn role_text(role: MessageRole) -> &'static str {
    match role {
        MessageRole::User => "user",
        MessageRole::Assistant => "assistant",
    }
}

fn status_text(status: MessageStatus) -> &'static str {
    match status {
        MessageStatus::Streaming => "streaming",
        MessageStatus::Completed => "completed",
        MessageStatus::Cancelled => "cancelled",
        MessageStatus::Failed => "failed",
    }
}

fn parse_role(value: &str) -> Result<MessageRole, RepositoryFailure> {
    match value {
        "user" => Ok(MessageRole::User),
        "assistant" => Ok(MessageRole::Assistant),
        _ => Err(RepositoryFailure::CorruptData),
    }
}

fn parse_status(value: &str) -> Result<MessageStatus, RepositoryFailure> {
    match value {
        "streaming" => Ok(MessageStatus::Streaming),
        "completed" => Ok(MessageStatus::Completed),
        "cancelled" => Ok(MessageStatus::Cancelled),
        "failed" => Ok(MessageStatus::Failed),
        _ => Err(RepositoryFailure::CorruptData),
    }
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
    use std::time::{SystemTime, UNIX_EPOCH};

    fn path(label: &str) -> std::path::PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "capri-chat-{label}-{}-{nonce}.sqlite3",
            std::process::id()
        ))
    }

    fn chat() -> Conversation {
        Conversation::new(
            ConversationId::new("chat-1").unwrap(),
            "Local conversation",
            100,
        )
        .unwrap()
    }

    #[test]
    fn history_order_and_completed_state_survive_reopen() {
        let path = path("roundtrip");
        {
            let mut repo = SqliteConversationRepository::open(&path).unwrap();
            let conversation = chat();
            repo.create_conversation(&conversation).unwrap();
            let user = Message::user(
                MessageId::new("user-1").unwrap(),
                conversation.id().clone(),
                1,
                "question",
                101,
            )
            .unwrap();
            repo.insert_message(&user).unwrap();
            let mut assistant = Message::assistant_streaming(
                MessageId::new("assistant-1").unwrap(),
                conversation.id().clone(),
                2,
                102,
            )
            .unwrap();
            repo.insert_message(&assistant).unwrap();
            assistant.append_text("answer", 103).unwrap();
            assert!(repo.update_message(&assistant).unwrap());
            assistant.complete(104).unwrap();
            assert!(repo.update_message(&assistant).unwrap());
        }
        {
            let repo = SqliteConversationRepository::open(&path).unwrap();
            let conversation = repo
                .find_conversation(&ConversationId::new("chat-1").unwrap())
                .unwrap()
                .unwrap();
            assert_eq!(conversation.created_at_unix_ms(), 100);
            assert_eq!(conversation.updated_at_unix_ms(), 104);
            let messages = repo.list_messages(conversation.id()).unwrap();
            assert_eq!(messages.len(), 2);
            assert_eq!(messages[0].sequence(), 1);
            assert_eq!(messages[1].text_content(), "answer");
            assert_eq!(messages[1].status(), MessageStatus::Completed);
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn renamed_conversation_title_survives_reopen_and_rejects_stale_updates() {
        let path = path("rename");
        {
            let mut repo = SqliteConversationRepository::open(&path).unwrap();
            let original = chat();
            repo.create_conversation(&original).unwrap();

            let mut renamed = original.clone();
            renamed.rename("Projeto Capri", 101).unwrap();
            assert!(repo.rename_conversation(&renamed).unwrap());

            let mut stale = original.clone();
            stale.rename("Título antigo", 100).unwrap();
            assert!(!repo.rename_conversation(&stale).unwrap());
        }
        {
            let repo = SqliteConversationRepository::open(&path).unwrap();
            let conversation = repo
                .find_conversation(&ConversationId::new("chat-1").unwrap())
                .unwrap()
                .unwrap();
            assert_eq!(conversation.title(), "Projeto Capri");
            assert_eq!(conversation.updated_at_unix_ms(), 101);
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn deleting_conversation_cascades_messages_and_survives_reopen() {
        let path = path("delete");
        let conversation_id = ConversationId::new("chat-1").unwrap();
        {
            let mut repo = SqliteConversationRepository::open(&path).unwrap();
            let conversation = chat();
            repo.create_conversation(&conversation).unwrap();
            repo.insert_message(
                &Message::user(
                    MessageId::new("delete-user").unwrap(),
                    conversation.id().clone(),
                    1,
                    "private content to remove",
                    101,
                )
                .unwrap(),
            )
            .unwrap();

            assert!(repo.delete_conversation(&conversation_id).unwrap());
            assert_eq!(
                repo.connection
                    .query_row("PRAGMA secure_delete", [], |row| row.get::<_, i64>(0))
                    .unwrap(),
                1
            );
            assert!(repo.find_conversation(&conversation_id).unwrap().is_none());
            assert!(repo.list_messages(&conversation_id).unwrap().is_empty());
            assert!(!repo.delete_conversation(&conversation_id).unwrap());
        }
        {
            let repo = SqliteConversationRepository::open(&path).unwrap();
            assert!(repo.find_conversation(&conversation_id).unwrap().is_none());
            assert!(repo.list_messages(&conversation_id).unwrap().is_empty());
            let remaining_messages: i64 = repo
                .connection
                .query_row("SELECT COUNT(*) FROM messages", [], |row| row.get(0))
                .unwrap();
            assert_eq!(remaining_messages, 0);
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn deletion_refuses_a_conversation_with_an_active_stream() {
        let path = path("delete-active");
        {
            let mut repo = SqliteConversationRepository::open(&path).unwrap();
            let conversation = chat();
            repo.create_conversation(&conversation).unwrap();
            repo.insert_message(
                &Message::assistant_streaming(
                    MessageId::new("active-assistant").unwrap(),
                    conversation.id().clone(),
                    1,
                    101,
                )
                .unwrap(),
            )
            .unwrap();

            assert_eq!(
                repo.delete_conversation(conversation.id()),
                Err(RepositoryFailure::Conflict)
            );
            assert!(repo.find_conversation(conversation.id()).unwrap().is_some());
            assert_eq!(repo.list_messages(conversation.id()).unwrap().len(), 1);
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn storage_failure_does_not_partially_remove_conversation_history() {
        let path = path("delete-failure");
        let conversation_id = ConversationId::new("chat-1").unwrap();
        {
            let mut repo = SqliteConversationRepository::open(&path).unwrap();
            let conversation = chat();
            repo.create_conversation(&conversation).unwrap();
            repo.insert_message(
                &Message::user(
                    MessageId::new("delete-failure-user").unwrap(),
                    conversation.id().clone(),
                    1,
                    "history must survive a failed deletion",
                    101,
                )
                .unwrap(),
            )
            .unwrap();
            repo.connection
                .execute_batch(
                    "CREATE TRIGGER abort_conversation_delete
                     AFTER DELETE ON conversations
                     BEGIN
                         SELECT RAISE(ABORT, 'injected storage failure');
                     END;",
                )
                .unwrap();

            assert!(repo.delete_conversation(&conversation_id).is_err());
            assert!(repo.find_conversation(&conversation_id).unwrap().is_some());
            let messages = repo.list_messages(&conversation_id).unwrap();
            assert_eq!(messages.len(), 1);
            assert_eq!(
                messages[0].text_content(),
                "history must survive a failed deletion"
            );
        }
        {
            let repo = SqliteConversationRepository::open(&path).unwrap();
            assert!(repo.find_conversation(&conversation_id).unwrap().is_some());
            let messages = repo.list_messages(&conversation_id).unwrap();
            assert_eq!(messages.len(), 1);
            assert_eq!(
                messages[0].text_content(),
                "history must survive a failed deletion"
            );
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn interrupted_streams_recover_as_failed_and_not_completed() {
        let path = path("recovery");
        {
            let mut repo = SqliteConversationRepository::open(&path).unwrap();
            let conversation = chat();
            repo.create_conversation(&conversation).unwrap();
            let mut assistant = Message::assistant_streaming(
                MessageId::new("open-stream").unwrap(),
                conversation.id().clone(),
                1,
                101,
            )
            .unwrap();
            repo.insert_message(&assistant).unwrap();
            assistant.append_text("partial", 102).unwrap();
            assert!(repo.update_message(&assistant).unwrap());
        }
        {
            let mut repo = SqliteConversationRepository::open(&path).unwrap();
            assert_eq!(repo.recover_interrupted_messages(200).unwrap(), 1);
            assert_eq!(repo.recover_interrupted_messages(201).unwrap(), 0);
            let messages = repo
                .list_messages(&ConversationId::new("chat-1").unwrap())
                .unwrap();
            assert_eq!(messages[0].text_content(), "partial");
            assert_eq!(messages[0].status(), MessageStatus::Failed);
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn migration_checksum_mismatch_fails_closed() {
        let path = path("checksum");
        let connection = Connection::open(&path).unwrap();
        connection.execute_batch(MIGRATIONS_SQL).unwrap();
        connection
            .execute(
                "INSERT INTO capri_conversation_migrations(version,checksum) VALUES (1,'wrong')",
                [],
            )
            .unwrap();
        drop(connection);
        assert!(matches!(
            SqliteConversationRepository::open(&path),
            Err(RepositoryFailure::CorruptData)
        ));
        std::fs::remove_file(path).unwrap();
    }
}
