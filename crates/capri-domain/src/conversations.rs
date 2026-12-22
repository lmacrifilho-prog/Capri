//! Entidades e invariantes puras para conversas locais.

#![forbid(unsafe_code)]

use std::fmt;

const MAX_ID_LENGTH: usize = 96;
const MAX_TITLE_LENGTH: usize = 120;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversationValueError {
    InvalidId,
    InvalidTitle,
    InvalidTimestamp,
    InvalidSequence,
    EmptyContent,
    InvalidTransition,
}

fn validate_id(value: &str) -> Result<(), ConversationValueError> {
    if value.is_empty()
        || value.len() > MAX_ID_LENGTH
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(ConversationValueError::InvalidId);
    }
    Ok(())
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConversationId(String);

impl ConversationId {
    pub fn new(value: impl Into<String>) -> Result<Self, ConversationValueError> {
        let value = value.into();
        validate_id(&value)?;
        Ok(Self(value))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for ConversationId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("ConversationId").field(&self.0).finish()
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MessageId(String);

impl MessageId {
    pub fn new(value: impl Into<String>) -> Result<Self, ConversationValueError> {
        let value = value.into();
        validate_id(&value)?;
        Ok(Self(value))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for MessageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("MessageId").field(&self.0).finish()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageRole {
    User,
    Assistant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageStatus {
    Streaming,
    Completed,
    Cancelled,
    Failed,
}

#[derive(Clone, PartialEq, Eq)]
pub enum MessagePart {
    Text(String),
}

impl MessagePart {
    pub fn text(&self) -> &str {
        match self {
            Self::Text(value) => value,
        }
    }
}

impl fmt::Debug for MessagePart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text(value) => f
                .debug_struct("Text")
                .field("characters", &value.chars().count())
                .field("content", &"[redacted]")
                .finish(),
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct Conversation {
    id: ConversationId,
    title: String,
    created_at_unix_ms: i64,
    updated_at_unix_ms: i64,
}

impl Conversation {
    pub fn new(
        id: ConversationId,
        title: impl Into<String>,
        timestamp: i64,
    ) -> Result<Self, ConversationValueError> {
        let title = title.into();
        if title.trim().is_empty()
            || title.trim() != title
            || title.chars().count() > MAX_TITLE_LENGTH
            || title.chars().any(char::is_control)
        {
            return Err(ConversationValueError::InvalidTitle);
        }
        if timestamp <= 0 {
            return Err(ConversationValueError::InvalidTimestamp);
        }
        Ok(Self {
            id,
            title,
            created_at_unix_ms: timestamp,
            updated_at_unix_ms: timestamp,
        })
    }
    /// Reconstructs a persisted conversation while re-applying domain invariants.
    pub fn restored(
        id: ConversationId,
        title: impl Into<String>,
        created_at_unix_ms: i64,
        updated_at_unix_ms: i64,
    ) -> Result<Self, ConversationValueError> {
        if updated_at_unix_ms < created_at_unix_ms {
            return Err(ConversationValueError::InvalidTimestamp);
        }
        let mut conversation = Self::new(id, title, created_at_unix_ms)?;
        conversation.updated_at_unix_ms = updated_at_unix_ms;
        Ok(conversation)
    }

    pub fn id(&self) -> &ConversationId {
        &self.id
    }
    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn created_at_unix_ms(&self) -> i64 {
        self.created_at_unix_ms
    }
    pub fn updated_at_unix_ms(&self) -> i64 {
        self.updated_at_unix_ms
    }
    pub fn rename(
        &mut self,
        title: impl Into<String>,
        timestamp: i64,
    ) -> Result<(), ConversationValueError> {
        let title = title.into();
        if title.trim().is_empty()
            || title.trim() != title
            || title.chars().count() > MAX_TITLE_LENGTH
            || title.chars().any(char::is_control)
        {
            return Err(ConversationValueError::InvalidTitle);
        }
        if timestamp < self.updated_at_unix_ms {
            return Err(ConversationValueError::InvalidTimestamp);
        }
        self.title = title;
        self.updated_at_unix_ms = timestamp;
        Ok(())
    }
}

impl fmt::Debug for Conversation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Conversation")
            .field("id", &self.id)
            .field("title", &"[redacted]")
            .field("created_at_unix_ms", &self.created_at_unix_ms)
            .field("updated_at_unix_ms", &self.updated_at_unix_ms)
            .finish()
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct Message {
    id: MessageId,
    conversation_id: ConversationId,
    sequence: u64,
    role: MessageRole,
    parts: Vec<MessagePart>,
    status: MessageStatus,
    created_at_unix_ms: i64,
    updated_at_unix_ms: i64,
}

impl Message {
    pub fn user(
        id: MessageId,
        conversation_id: ConversationId,
        sequence: u64,
        content: impl Into<String>,
        timestamp: i64,
    ) -> Result<Self, ConversationValueError> {
        Self::new(
            id,
            conversation_id,
            sequence,
            MessageRole::User,
            content.into(),
            MessageStatus::Completed,
            timestamp,
        )
    }
    pub fn assistant_streaming(
        id: MessageId,
        conversation_id: ConversationId,
        sequence: u64,
        timestamp: i64,
    ) -> Result<Self, ConversationValueError> {
        Self::new(
            id,
            conversation_id,
            sequence,
            MessageRole::Assistant,
            String::new(),
            MessageStatus::Streaming,
            timestamp,
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub fn restored(
        id: MessageId,
        conversation_id: ConversationId,
        sequence: u64,
        role: MessageRole,
        content: impl Into<String>,
        status: MessageStatus,
        created: i64,
        updated: i64,
    ) -> Result<Self, ConversationValueError> {
        let value = Self::new(
            id,
            conversation_id,
            sequence,
            role,
            content.into(),
            status,
            created,
        )?;
        if updated < created {
            return Err(ConversationValueError::InvalidTimestamp);
        }
        Ok(Self {
            updated_at_unix_ms: updated,
            ..value
        })
    }
    fn new(
        id: MessageId,
        conversation_id: ConversationId,
        sequence: u64,
        role: MessageRole,
        content: String,
        status: MessageStatus,
        timestamp: i64,
    ) -> Result<Self, ConversationValueError> {
        if sequence == 0 {
            return Err(ConversationValueError::InvalidSequence);
        }
        if timestamp <= 0 {
            return Err(ConversationValueError::InvalidTimestamp);
        }
        if role == MessageRole::User && status != MessageStatus::Completed {
            return Err(ConversationValueError::InvalidTransition);
        }
        if role == MessageRole::Assistant
            && status == MessageStatus::Completed
            && content.trim().is_empty()
        {
            return Err(ConversationValueError::EmptyContent);
        }
        let parts = if content.is_empty() {
            Vec::new()
        } else {
            vec![MessagePart::Text(content)]
        };
        Ok(Self {
            id,
            conversation_id,
            sequence,
            role,
            parts,
            status,
            created_at_unix_ms: timestamp,
            updated_at_unix_ms: timestamp,
        })
    }
    pub fn id(&self) -> &MessageId {
        &self.id
    }
    pub fn conversation_id(&self) -> &ConversationId {
        &self.conversation_id
    }
    pub fn sequence(&self) -> u64 {
        self.sequence
    }
    pub fn role(&self) -> MessageRole {
        self.role
    }
    pub fn parts(&self) -> &[MessagePart] {
        &self.parts
    }
    pub fn status(&self) -> MessageStatus {
        self.status
    }
    pub fn created_at_unix_ms(&self) -> i64 {
        self.created_at_unix_ms
    }
    pub fn updated_at_unix_ms(&self) -> i64 {
        self.updated_at_unix_ms
    }
    pub fn text_content(&self) -> String {
        self.parts.iter().map(MessagePart::text).collect()
    }
    pub fn append_text(
        &mut self,
        delta: &str,
        timestamp: i64,
    ) -> Result<(), ConversationValueError> {
        if self.role != MessageRole::Assistant
            || self.status != MessageStatus::Streaming
            || delta.is_empty()
        {
            return Err(ConversationValueError::InvalidTransition);
        }
        if timestamp < self.updated_at_unix_ms {
            return Err(ConversationValueError::InvalidTimestamp);
        }
        match self.parts.last_mut() {
            Some(MessagePart::Text(value)) => value.push_str(delta),
            None => self.parts.push(MessagePart::Text(delta.to_owned())),
        }
        self.updated_at_unix_ms = timestamp;
        Ok(())
    }
    pub fn complete(&mut self, timestamp: i64) -> Result<(), ConversationValueError> {
        if self.role != MessageRole::Assistant
            || self.status != MessageStatus::Streaming
            || self.text_content().trim().is_empty()
        {
            return Err(ConversationValueError::InvalidTransition);
        }
        self.transition(MessageStatus::Completed, timestamp)
    }
    pub fn cancel(&mut self, timestamp: i64) -> Result<(), ConversationValueError> {
        if self.role != MessageRole::Assistant || self.status != MessageStatus::Streaming {
            return Err(ConversationValueError::InvalidTransition);
        }
        self.transition(MessageStatus::Cancelled, timestamp)
    }
    pub fn fail(&mut self, timestamp: i64) -> Result<(), ConversationValueError> {
        if self.role != MessageRole::Assistant || self.status != MessageStatus::Streaming {
            return Err(ConversationValueError::InvalidTransition);
        }
        self.transition(MessageStatus::Failed, timestamp)
    }
    fn transition(
        &mut self,
        status: MessageStatus,
        timestamp: i64,
    ) -> Result<(), ConversationValueError> {
        if timestamp < self.updated_at_unix_ms {
            return Err(ConversationValueError::InvalidTimestamp);
        }
        self.status = status;
        self.updated_at_unix_ms = timestamp;
        Ok(())
    }
}

impl fmt::Debug for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Message")
            .field("id", &self.id)
            .field("conversation_id", &self.conversation_id)
            .field("sequence", &self.sequence)
            .field("role", &self.role)
            .field("status", &self.status)
            .field("characters", &self.text_content().chars().count())
            .field("content", &"[redacted]")
            .field("created_at_unix_ms", &self.created_at_unix_ms)
            .field("updated_at_unix_ms", &self.updated_at_unix_ms)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn conversation_id() -> ConversationId {
        ConversationId::new("conversation-1").unwrap()
    }
    #[test]
    fn conversation_restoration_preserves_timestamps_and_rejects_invalid_order() {
        let id = conversation_id();
        let restored = Conversation::restored(id.clone(), "restored", 100, 125).unwrap();
        assert_eq!(restored.created_at_unix_ms(), 100);
        assert_eq!(restored.updated_at_unix_ms(), 125);
        assert!(Conversation::restored(id, "invalid", 125, 100).is_err());
    }

    #[test]
    fn assistant_must_receive_done_before_becoming_completed() {
        let mut message = Message::assistant_streaming(
            MessageId::new("message-1").unwrap(),
            conversation_id(),
            1,
            100,
        )
        .unwrap();
        assert_eq!(message.status(), MessageStatus::Streaming);
        assert!(
            message.complete(101).is_err(),
            "empty partial output cannot be reported as completed"
        );
        message.append_text("partial", 102).unwrap();
        message.cancel(103).unwrap();
        assert_eq!(message.status(), MessageStatus::Cancelled);
        assert!(
            message.complete(104).is_err(),
            "cancelled output cannot later become completed"
        );
    }
    #[test]
    fn completed_assistant_requires_non_empty_content_and_terminal_state_is_immutable() {
        let mut message = Message::assistant_streaming(
            MessageId::new("message-2").unwrap(),
            conversation_id(),
            1,
            100,
        )
        .unwrap();
        message.append_text("answer", 101).unwrap();
        message.complete(102).unwrap();
        assert_eq!(message.status(), MessageStatus::Completed);
        assert!(message.append_text("late", 103).is_err());
        assert!(message.fail(104).is_err());
    }
    #[test]
    fn user_messages_are_always_completed() {
        let message = Message::user(
            MessageId::new("message-3").unwrap(),
            conversation_id(),
            1,
            "question",
            100,
        )
        .unwrap();
        assert_eq!(message.role(), MessageRole::User);
        assert_eq!(message.status(), MessageStatus::Completed);
    }
    #[test]
    fn debug_redacts_conversation_title_and_message_content() {
        let conversation =
            Conversation::new(conversation_id(), "private-title-marker", 100).unwrap();
        let message = Message::user(
            MessageId::new("message-4").unwrap(),
            conversation_id(),
            1,
            "private-message-marker",
            100,
        )
        .unwrap();
        let rendered = format!("{conversation:?} {message:?}");
        assert!(!rendered.contains("private-title-marker"));
        assert!(!rendered.contains("private-message-marker"));
        assert!(rendered.contains("redacted"));
    }
    #[test]
    fn message_ids_and_sequences_are_validated() {
        assert!(ConversationId::new("../other-chat").is_err());
        assert!(MessageId::new("contains space").is_err());
        assert!(
            Message::user(
                MessageId::new("message-5").unwrap(),
                conversation_id(),
                0,
                "x",
                100
            )
            .is_err()
        );
    }
}
