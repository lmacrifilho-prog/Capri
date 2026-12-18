//! Contratos de aplicação para conversa, contexto e geração.

#![forbid(unsafe_code)]

use crate::provider_gateway::{ProviderFailure, RepositoryFailure};
use capri_domain::ProviderProfile;
use capri_domain::conversations::{
    Conversation, ConversationId, Message, MessageId, MessageRole, MessageStatus,
};
use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

pub trait ConversationRepository: Send {
    fn create_conversation(&mut self, conversation: &Conversation)
    -> Result<(), RepositoryFailure>;
    fn find_conversation(
        &self,
        id: &ConversationId,
    ) -> Result<Option<Conversation>, RepositoryFailure>;
    fn list_conversations(&self) -> Result<Vec<Conversation>, RepositoryFailure>;
    fn rename_conversation(
        &mut self,
        conversation: &Conversation,
    ) -> Result<bool, RepositoryFailure>;
    fn list_messages(
        &self,
        conversation_id: &ConversationId,
    ) -> Result<Vec<Message>, RepositoryFailure>;
    fn insert_message(&mut self, message: &Message) -> Result<(), RepositoryFailure>;
    fn update_message(&mut self, message: &Message) -> Result<bool, RepositoryFailure>;
    fn recover_interrupted_messages(
        &mut self,
        timestamp_unix_ms: i64,
    ) -> Result<usize, RepositoryFailure>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversationStorageStatus {
    NotConfigured,
    Ready,
    Unavailable,
}

/// Serialized access to the conversation repository; callers dispatch disk I/O
/// on an application worker, never from the GPUI render thread.
#[derive(Clone)]
pub struct ConversationRepositoryHandle {
    repository: Arc<Mutex<Box<dyn ConversationRepository>>>,
}

impl fmt::Debug for ConversationRepositoryHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ConversationRepositoryHandle([configured])")
    }
}

impl ConversationRepositoryHandle {
    pub fn new<R>(repository: R) -> Self
    where
        R: ConversationRepository + 'static,
    {
        Self {
            repository: Arc::new(Mutex::new(Box::new(repository))),
        }
    }

    fn lock(&self) -> Result<MutexGuard<'_, Box<dyn ConversationRepository>>, RepositoryFailure> {
        self.repository
            .lock()
            .map_err(|_| RepositoryFailure::Unavailable)
    }

    pub fn create_conversation(
        &self,
        conversation: &Conversation,
    ) -> Result<(), RepositoryFailure> {
        self.lock()?.create_conversation(conversation)
    }

    pub fn find_conversation(
        &self,
        id: &ConversationId,
    ) -> Result<Option<Conversation>, RepositoryFailure> {
        self.lock()?.find_conversation(id)
    }

    pub fn list_conversations(&self) -> Result<Vec<Conversation>, RepositoryFailure> {
        self.lock()?.list_conversations()
    }

    pub fn rename_conversation(
        &self,
        conversation: &Conversation,
    ) -> Result<bool, RepositoryFailure> {
        self.lock()?.rename_conversation(conversation)
    }

    pub fn list_messages(&self, id: &ConversationId) -> Result<Vec<Message>, RepositoryFailure> {
        self.lock()?.list_messages(id)
    }

    pub fn insert_message(&self, message: &Message) -> Result<(), RepositoryFailure> {
        self.lock()?.insert_message(message)
    }

    pub fn update_message(&self, message: &Message) -> Result<bool, RepositoryFailure> {
        self.lock()?.update_message(message)
    }

    pub fn recover_interrupted_messages(
        &self,
        timestamp_unix_ms: i64,
    ) -> Result<usize, RepositoryFailure> {
        self.lock()?.recover_interrupted_messages(timestamp_unix_ms)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextExclusionReason {
    NotCompleted,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExcludedContextMessage {
    pub message_id: String,
    pub reason: ContextExclusionReason,
}

#[derive(Clone, PartialEq, Eq)]
pub struct ProviderChatMessage {
    role: MessageRole,
    content: String,
    source_message_id: String,
}

impl ProviderChatMessage {
    pub fn role(&self) -> MessageRole {
        self.role
    }
    pub fn content(&self) -> &str {
        &self.content
    }
    pub fn source_message_id(&self) -> &str {
        &self.source_message_id
    }
}

impl fmt::Debug for ProviderChatMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProviderChatMessage")
            .field("role", &self.role)
            .field("characters", &self.content.chars().count())
            .field("source_message_id", &self.source_message_id)
            .field("content", &"[redacted]")
            .finish()
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct ContextSnapshot {
    conversation_id: ConversationId,
    messages: Vec<ProviderChatMessage>,
    included_message_ids: Vec<String>,
    excluded_messages: Vec<ExcludedContextMessage>,
    total_characters: usize,
}

impl ContextSnapshot {
    pub fn build(
        conversation_id: &ConversationId,
        messages: &[Message],
    ) -> Result<Self, ContextBuildError> {
        let mut included = Vec::new();
        let mut included_ids = Vec::new();
        let mut excluded = Vec::new();
        let mut last_sequence = 0_u64;
        let mut total_characters = 0_usize;
        for message in messages {
            if message.conversation_id() != conversation_id {
                return Err(ContextBuildError::ForeignConversation);
            }
            if message.sequence() <= last_sequence {
                return Err(ContextBuildError::MessagesOutOfOrder);
            }
            last_sequence = message.sequence();
            if message.status() != MessageStatus::Completed {
                excluded.push(ExcludedContextMessage {
                    message_id: message.id().as_str().to_owned(),
                    reason: ContextExclusionReason::NotCompleted,
                });
                continue;
            }
            let content = message.text_content();
            if content.is_empty() {
                return Err(ContextBuildError::EmptyCompletedMessage);
            }
            total_characters = total_characters
                .checked_add(content.chars().count())
                .ok_or(ContextBuildError::ContextSizeOverflow)?;
            included_ids.push(message.id().as_str().to_owned());
            included.push(ProviderChatMessage {
                role: message.role(),
                content,
                source_message_id: message.id().as_str().to_owned(),
            });
        }
        Ok(Self {
            conversation_id: conversation_id.clone(),
            messages: included,
            included_message_ids: included_ids,
            excluded_messages: excluded,
            total_characters,
        })
    }
    pub fn conversation_id(&self) -> &ConversationId {
        &self.conversation_id
    }
    pub fn messages(&self) -> &[ProviderChatMessage] {
        &self.messages
    }
    pub fn included_message_ids(&self) -> &[String] {
        &self.included_message_ids
    }
    pub fn excluded_messages(&self) -> &[ExcludedContextMessage] {
        &self.excluded_messages
    }
    pub fn total_characters(&self) -> usize {
        self.total_characters
    }
}

impl fmt::Debug for ContextSnapshot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ContextSnapshot")
            .field("conversation_id", &self.conversation_id)
            .field("included_message_count", &self.messages.len())
            .field("included_message_ids", &self.included_message_ids)
            .field("excluded_messages", &self.excluded_messages)
            .field("total_characters", &self.total_characters)
            .field("content", &"[redacted]")
            .finish()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextBuildError {
    ForeignConversation,
    MessagesOutOfOrder,
    EmptyCompletedMessage,
    ContextSizeOverflow,
}

#[derive(Clone, Default)]
pub struct ConversationCancellation {
    requested: Arc<AtomicBool>,
}

impl ConversationCancellation {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn request(&self) -> bool {
        !self.requested.swap(true, Ordering::AcqRel)
    }
    pub fn is_requested(&self) -> bool {
        self.requested.load(Ordering::Acquire)
    }
}

impl fmt::Debug for ConversationCancellation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConversationCancellation")
            .field("requested", &self.is_requested())
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatCompletionMetadata {
    pub model: String,
    pub done_reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatGenerationFailure {
    Provider(ProviderFailure),
    Persistence(RepositoryFailure),
    Cancelled,
    IncompleteStream,
    InvalidProfile,
    ConversationNotFound,
    ContextInvalid,
    InvalidMessage,
}

pub trait ChatGenerationAdapter: Send + Sync {
    fn generate_stream(
        &self,
        profile: &ProviderProfile,
        context: &ContextSnapshot,
        cancellation: &ConversationCancellation,
        on_delta: &mut dyn FnMut(&str) -> Result<(), ChatGenerationFailure>,
    ) -> Result<ChatCompletionMetadata, ChatGenerationFailure>;
}

/// Application use case for local chat. It pins one validated provider profile
/// for the entire request and persists the user message before invoking I/O.
#[derive(Clone)]
pub struct ConversationService {
    repository: ConversationRepositoryHandle,
    adapter: Arc<dyn ChatGenerationAdapter>,
}

impl fmt::Debug for ConversationService {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ConversationService([configured])")
    }
}

impl ConversationService {
    pub fn new(
        repository: ConversationRepositoryHandle,
        adapter: Arc<dyn ChatGenerationAdapter>,
    ) -> Self {
        Self {
            repository,
            adapter,
        }
    }

    pub fn list_conversations(&self) -> Result<Vec<Conversation>, RepositoryFailure> {
        self.repository.list_conversations()
    }

    pub fn list_messages(&self, conversation_id: &str) -> Result<Vec<Message>, RepositoryFailure> {
        let id = ConversationId::new(conversation_id.to_owned())
            .map_err(|_| RepositoryFailure::InvalidState)?;
        self.repository.list_messages(&id)
    }

    pub fn create_conversation(
        &self,
        title: impl Into<String>,
    ) -> Result<Conversation, RepositoryFailure> {
        let timestamp = unix_timestamp_ms().ok_or(RepositoryFailure::InvalidState)?;
        let id = ConversationId::new(next_identifier("chat", timestamp))
            .map_err(|_| RepositoryFailure::InvalidState)?;
        let conversation =
            Conversation::new(id, title, timestamp).map_err(|_| RepositoryFailure::InvalidState)?;
        self.repository.create_conversation(&conversation)?;
        Ok(conversation)
    }

    pub fn send_message(
        &self,
        conversation_id: &str,
        profile: &ProviderProfile,
        content: &str,
        cancellation: &ConversationCancellation,
    ) -> Result<Message, ChatGenerationFailure> {
        if cancellation.is_requested() {
            return Err(ChatGenerationFailure::Cancelled);
        }
        if content.trim().is_empty() || content.chars().count() > 64_000 {
            return Err(ChatGenerationFailure::InvalidMessage);
        }
        if profile.state() != capri_domain::ProviderProfileState::Ready
            || profile.key().provider_id().as_str() != "ollama"
            || profile.secret_reference().is_some()
            || profile.model_digest().is_none()
        {
            return Err(ChatGenerationFailure::InvalidProfile);
        }
        let conversation_id = ConversationId::new(conversation_id.to_owned())
            .map_err(|_| ChatGenerationFailure::ConversationNotFound)?;
        if self
            .repository
            .find_conversation(&conversation_id)
            .map_err(ChatGenerationFailure::Persistence)?
            .is_none()
        {
            return Err(ChatGenerationFailure::ConversationNotFound);
        }

        let history = self
            .repository
            .list_messages(&conversation_id)
            .map_err(ChatGenerationFailure::Persistence)?;
        let next_sequence = history
            .last()
            .map(|message| message.sequence())
            .unwrap_or(0)
            .checked_add(1)
            .ok_or(ChatGenerationFailure::InvalidMessage)?;
        let user_timestamp = unix_timestamp_ms().ok_or(ChatGenerationFailure::InvalidMessage)?;
        let user_message = Message::user(
            MessageId::new(next_identifier("user", user_timestamp))
                .map_err(|_| ChatGenerationFailure::InvalidMessage)?,
            conversation_id.clone(),
            next_sequence,
            content.to_owned(),
            user_timestamp,
        )
        .map_err(|_| ChatGenerationFailure::InvalidMessage)?;
        self.repository
            .insert_message(&user_message)
            .map_err(ChatGenerationFailure::Persistence)?;

        let context_messages = self
            .repository
            .list_messages(&conversation_id)
            .map_err(ChatGenerationFailure::Persistence)?;
        let context = ContextSnapshot::build(&conversation_id, &context_messages)
            .map_err(|_| ChatGenerationFailure::ContextInvalid)?;

        let assistant_timestamp = unix_timestamp_ms()
            .ok_or(ChatGenerationFailure::InvalidMessage)?
            .max(user_timestamp);
        let mut assistant = Message::assistant_streaming(
            MessageId::new(next_identifier("assistant", assistant_timestamp))
                .map_err(|_| ChatGenerationFailure::InvalidMessage)?,
            conversation_id.clone(),
            next_sequence
                .checked_add(1)
                .ok_or(ChatGenerationFailure::InvalidMessage)?,
            assistant_timestamp,
        )
        .map_err(|_| ChatGenerationFailure::InvalidMessage)?;
        self.repository
            .insert_message(&assistant)
            .map_err(ChatGenerationFailure::Persistence)?;

        let repository = self.repository.clone();
        let mut last_timestamp = assistant_timestamp;
        let generation =
            self.adapter
                .generate_stream(profile, &context, cancellation, &mut |delta| {
                    let timestamp = unix_timestamp_ms()
                        .ok_or(ChatGenerationFailure::InvalidMessage)?
                        .max(last_timestamp);
                    assistant
                        .append_text(delta, timestamp)
                        .map_err(|_| ChatGenerationFailure::InvalidMessage)?;
                    if !repository
                        .update_message(&assistant)
                        .map_err(ChatGenerationFailure::Persistence)?
                    {
                        return Err(ChatGenerationFailure::Persistence(
                            RepositoryFailure::Conflict,
                        ));
                    }
                    last_timestamp = timestamp;
                    Ok(())
                });

        match generation {
            Ok(_metadata) => {
                let timestamp = unix_timestamp_ms()
                    .ok_or(ChatGenerationFailure::InvalidMessage)?
                    .max(last_timestamp);
                assistant
                    .complete(timestamp)
                    .map_err(|_| ChatGenerationFailure::InvalidMessage)?;
                if !self
                    .repository
                    .update_message(&assistant)
                    .map_err(ChatGenerationFailure::Persistence)?
                {
                    return Err(ChatGenerationFailure::Persistence(
                        RepositoryFailure::Conflict,
                    ));
                }
                Ok(assistant)
            }
            Err(error) => {
                let timestamp = unix_timestamp_ms()
                    .ok_or(ChatGenerationFailure::InvalidMessage)?
                    .max(last_timestamp);
                match error {
                    ChatGenerationFailure::Cancelled => {
                        assistant
                            .cancel(timestamp)
                            .map_err(|_| ChatGenerationFailure::InvalidMessage)?;
                        if !self
                            .repository
                            .update_message(&assistant)
                            .map_err(ChatGenerationFailure::Persistence)?
                        {
                            return Err(ChatGenerationFailure::Persistence(
                                RepositoryFailure::Conflict,
                            ));
                        }
                        Err(ChatGenerationFailure::Cancelled)
                    }
                    other => {
                        assistant
                            .fail(timestamp)
                            .map_err(|_| ChatGenerationFailure::InvalidMessage)?;
                        if !self
                            .repository
                            .update_message(&assistant)
                            .map_err(ChatGenerationFailure::Persistence)?
                        {
                            return Err(ChatGenerationFailure::Persistence(
                                RepositoryFailure::Conflict,
                            ));
                        }
                        Err(other)
                    }
                }
            }
        }
    }

    pub fn recover_interrupted_messages(&self) -> Result<usize, RepositoryFailure> {
        let timestamp = unix_timestamp_ms().ok_or(RepositoryFailure::InvalidState)?;
        self.repository.recover_interrupted_messages(timestamp)
    }
}

fn unix_timestamp_ms() -> Option<i64> {
    use std::time::{SystemTime, UNIX_EPOCH};
    i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()?
            .as_millis(),
    )
    .ok()
}

fn next_identifier(prefix: &str, timestamp: i64) -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT_ID: AtomicU64 = AtomicU64::new(1);
    let sequence = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    format!("{prefix}-{timestamp}-{}-{sequence}", std::process::id())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversationOperationState {
    Idle,
    Streaming,
    Completed,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversationError {
    RepositoryUnavailable,
    ConversationNotFound,
    MessageNotFound,
    ProfileNotReady,
    ContextInvalid,
    ProviderFailed,
    IncompleteResponse,
    Cancelled,
    InvalidTransition,
}

#[cfg(test)]
mod tests {
    use super::*;
    use capri_domain::conversations::{ConversationValueError, MessagePart};
    fn conversation() -> Conversation {
        Conversation::new(ConversationId::new("chat-1").unwrap(), "Topic", 100).unwrap()
    }
    fn user(id: &str, seq: u64, text: &str) -> Message {
        Message::user(
            MessageId::new(id).unwrap(),
            ConversationId::new("chat-1").unwrap(),
            seq,
            text,
            100 + seq as i64,
        )
        .unwrap()
    }
    #[test]
    fn context_contains_only_completed_messages_from_selected_conversation() {
        let chat = conversation();
        let first = user("user-1", 1, "first question");
        let mut partial = Message::assistant_streaming(
            MessageId::new("assistant-1").unwrap(),
            chat.id().clone(),
            2,
            103,
        )
        .unwrap();
        partial.append_text("partial", 104).unwrap();
        let cancelled = {
            partial.cancel(105).unwrap();
            partial
        };
        let last = user("user-2", 3, "follow-up");
        let snapshot = ContextSnapshot::build(chat.id(), &[first, cancelled, last]).unwrap();
        assert_eq!(snapshot.messages().len(), 2);
        assert_eq!(snapshot.messages()[0].content(), "first question");
        assert_eq!(snapshot.messages()[1].content(), "follow-up");
        assert_eq!(
            snapshot.included_message_ids(),
            &["user-1".to_owned(), "user-2".to_owned()]
        );
        assert_eq!(snapshot.excluded_messages()[0].message_id, "assistant-1");
        assert_eq!(snapshot.total_characters(), 25);
    }
    #[test]
    fn context_rejects_foreign_or_out_of_order_messages() {
        let chat = conversation();
        let foreign = Message::user(
            MessageId::new("foreign-message").unwrap(),
            ConversationId::new("chat-2").unwrap(),
            1,
            "secret",
            101,
        )
        .unwrap();
        assert_eq!(
            ContextSnapshot::build(chat.id(), &[foreign]),
            Err(ContextBuildError::ForeignConversation)
        );
        let one = user("one", 1, "a");
        let two = user("two", 2, "b");
        assert_eq!(
            ContextSnapshot::build(chat.id(), &[two, one]),
            Err(ContextBuildError::MessagesOutOfOrder)
        );
    }
    #[test]
    fn context_debug_does_not_expose_message_content() {
        let chat = conversation();
        let snapshot = ContextSnapshot::build(
            chat.id(),
            &[user("user-secret", 1, "private-context-marker")],
        )
        .unwrap();
        let rendered = format!("{snapshot:?}");
        assert!(!rendered.contains("private-context-marker"));
        assert!(rendered.contains("redacted"));
    }
    #[test]
    fn cancellation_token_is_shared_and_idempotent() {
        let first = ConversationCancellation::new();
        let second = first.clone();
        assert!(!first.is_requested());
        assert!(first.request());
        assert!(second.is_requested());
        assert!(!second.request());
    }
    #[test]
    fn domain_restore_supports_cancelled_assistant_without_promoting_it() {
        let restored = Message::restored(
            MessageId::new("cancelled").unwrap(),
            ConversationId::new("chat-1").unwrap(),
            1,
            MessageRole::Assistant,
            "partial",
            MessageStatus::Cancelled,
            100,
            101,
        )
        .unwrap();
        assert_eq!(restored.status(), MessageStatus::Cancelled);
        let _ = MessagePart::Text("private".to_owned());
        let _ = ConversationValueError::InvalidTransition;
    }
}
