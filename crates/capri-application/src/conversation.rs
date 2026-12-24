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
    fn delete_conversation(&mut self, id: &ConversationId) -> Result<bool, RepositoryFailure>;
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversationMessageRole {
    User,
    Assistant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversationMessageStatus {
    Streaming,
    Completed,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversationSummary {
    pub id: String,
    pub title: String,
    pub created_at_unix_ms: i64,
    pub updated_at_unix_ms: i64,
}

impl From<Conversation> for ConversationSummary {
    fn from(conversation: Conversation) -> Self {
        Self {
            id: conversation.id().as_str().to_owned(),
            title: conversation.title().to_owned(),
            created_at_unix_ms: conversation.created_at_unix_ms(),
            updated_at_unix_ms: conversation.updated_at_unix_ms(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversationMessageItem {
    pub id: String,
    pub sequence: u64,
    pub role: ConversationMessageRole,
    pub status: ConversationMessageStatus,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConversationProgressUpdate {
    Message(ConversationMessageItem),
    TextDelta { message_id: String, text: String },
}

impl From<Message> for ConversationMessageItem {
    fn from(message: Message) -> Self {
        let role = match message.role() {
            MessageRole::User => ConversationMessageRole::User,
            MessageRole::Assistant => ConversationMessageRole::Assistant,
        };
        let status = match message.status() {
            MessageStatus::Streaming => ConversationMessageStatus::Streaming,
            MessageStatus::Completed => ConversationMessageStatus::Completed,
            MessageStatus::Cancelled => ConversationMessageStatus::Cancelled,
            MessageStatus::Failed => ConversationMessageStatus::Failed,
        };
        Self {
            id: message.id().as_str().to_owned(),
            sequence: message.sequence(),
            role,
            status,
            content: message.text_content(),
        }
    }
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

    pub fn delete_conversation(&self, id: &ConversationId) -> Result<bool, RepositoryFailure> {
        self.lock()?.delete_conversation(id)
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

pub const DEFAULT_CONTEXT_WINDOW_TOKENS: usize = 4_096;
pub const DEFAULT_RESPONSE_TOKEN_RESERVE: usize = 768;
pub const DEFAULT_CHAT_TEMPLATE_TOKEN_RESERVE: usize = 256;
pub const DEFAULT_INPUT_TOKEN_BUDGET: usize = DEFAULT_CONTEXT_WINDOW_TOKENS
    - DEFAULT_RESPONSE_TOKEN_RESERVE
    - DEFAULT_CHAT_TEMPLATE_TOKEN_RESERVE;
const PER_MESSAGE_TEMPLATE_TOKEN_RESERVE: usize = 16;

#[derive(Clone, PartialEq, Eq)]
pub struct ContextSnapshot {
    conversation_id: ConversationId,
    messages: Vec<ProviderChatMessage>,
    included_message_ids: Vec<String>,
    excluded_messages: Vec<ExcludedContextMessage>,
    truncated_message_ids: Vec<String>,
    total_characters: usize,
    input_token_upper_bound: usize,
    input_token_budget: usize,
}

impl ContextSnapshot {
    pub fn build(
        conversation_id: &ConversationId,
        messages: &[Message],
    ) -> Result<Self, ContextBuildError> {
        Self::build_with_token_budget(conversation_id, messages, DEFAULT_INPUT_TOKEN_BUDGET)
    }

    /// Builds a recent-first context under a conservative UTF-8 byte upper bound.
    ///
    /// A byte-level tokenizer cannot emit more text tokens than input bytes.
    /// Message framing overhead is reserved separately; this is intentionally
    /// conservative and is not presented as an exact model-specific token count.
    pub fn build_with_token_budget(
        conversation_id: &ConversationId,
        messages: &[Message],
        input_token_budget: usize,
    ) -> Result<Self, ContextBuildError> {
        if input_token_budget == 0 {
            return Err(ContextBuildError::InvalidTokenBudget);
        }

        let mut completed = Vec::new();
        let mut excluded = Vec::new();
        let mut last_sequence = 0_u64;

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
            completed.push(ProviderChatMessage {
                role: message.role(),
                content,
                source_message_id: message.id().as_str().to_owned(),
            });
        }

        let mut selected = Vec::new();
        let mut truncated = Vec::new();
        let mut input_token_upper_bound = 0_usize;

        for index in (0..completed.len()).rev() {
            let message = &completed[index];
            let message_cost = message
                .content()
                .len()
                .checked_add(PER_MESSAGE_TEMPLATE_TOKEN_RESERVE)
                .ok_or(ContextBuildError::ContextSizeOverflow)?;
            let next_total = input_token_upper_bound
                .checked_add(message_cost)
                .ok_or(ContextBuildError::ContextSizeOverflow)?;

            if next_total > input_token_budget {
                if selected.is_empty() {
                    return Err(ContextBuildError::LatestMessageExceedsBudget);
                }
                truncated.extend(
                    completed[..=index]
                        .iter()
                        .map(|older| older.source_message_id().to_owned()),
                );
                break;
            }

            input_token_upper_bound = next_total;
            selected.push(message.clone());
        }

        selected.reverse();

        let mut included_message_ids = Vec::with_capacity(selected.len());
        let mut total_characters = 0_usize;
        for message in &selected {
            included_message_ids.push(message.source_message_id().to_owned());
            total_characters = total_characters
                .checked_add(message.content().chars().count())
                .ok_or(ContextBuildError::ContextSizeOverflow)?;
        }

        Ok(Self {
            conversation_id: conversation_id.clone(),
            messages: selected,
            included_message_ids,
            excluded_messages: excluded,
            truncated_message_ids: truncated,
            total_characters,
            input_token_upper_bound,
            input_token_budget,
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
    pub fn truncated_message_ids(&self) -> &[String] {
        &self.truncated_message_ids
    }
    pub fn total_characters(&self) -> usize {
        self.total_characters
    }
    pub fn input_token_upper_bound(&self) -> usize {
        self.input_token_upper_bound
    }
    pub fn input_token_budget(&self) -> usize {
        self.input_token_budget
    }
}

impl fmt::Debug for ContextSnapshot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ContextSnapshot")
            .field("conversation_id", &self.conversation_id)
            .field("included_message_count", &self.messages.len())
            .field("included_message_ids", &self.included_message_ids)
            .field("excluded_messages", &self.excluded_messages)
            .field("truncated_message_ids", &self.truncated_message_ids)
            .field("total_characters", &self.total_characters)
            .field("input_token_upper_bound", &self.input_token_upper_bound)
            .field("input_token_budget", &self.input_token_budget)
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
    InvalidTokenBudget,
    LatestMessageExceedsBudget,
}

#[derive(Clone, Default)]
pub struct ConversationCancellation {
    requested: Arc<AtomicBool>,
}

impl ConversationCancellation {
    pub fn new() -> Self {
        Self::default()
    }

    pub(crate) fn from_shared_flag(requested: Arc<AtomicBool>) -> Self {
        Self { requested }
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
    ContextTooLarge,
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

    pub fn list_conversations(&self) -> Result<Vec<ConversationSummary>, RepositoryFailure> {
        self.repository
            .list_conversations()
            .map(|conversations| conversations.into_iter().map(Into::into).collect())
    }

    pub fn list_messages(
        &self,
        conversation_id: &str,
    ) -> Result<Vec<ConversationMessageItem>, RepositoryFailure> {
        let id = ConversationId::new(conversation_id.to_owned())
            .map_err(|_| RepositoryFailure::InvalidState)?;
        self.repository
            .list_messages(&id)
            .map(|messages| messages.into_iter().map(Into::into).collect())
    }

    pub fn rename_conversation(
        &self,
        conversation_id: &str,
        title: &str,
    ) -> Result<bool, RepositoryFailure> {
        let id = ConversationId::new(conversation_id.to_owned())
            .map_err(|_| RepositoryFailure::InvalidState)?;
        let Some(mut conversation) = self.repository.find_conversation(&id)? else {
            return Ok(false);
        };
        let timestamp = unix_timestamp_ms()
            .ok_or(RepositoryFailure::InvalidState)?
            .max(conversation.updated_at_unix_ms());
        conversation
            .rename(title.to_owned(), timestamp)
            .map_err(|_| RepositoryFailure::InvalidState)?;
        self.repository.rename_conversation(&conversation)
    }

    pub fn delete_conversation(&self, conversation_id: &str) -> Result<bool, RepositoryFailure> {
        let id = ConversationId::new(conversation_id.to_owned())
            .map_err(|_| RepositoryFailure::InvalidState)?;
        self.repository.delete_conversation(&id)
    }

    pub fn create_conversation(
        &self,
        title: impl Into<String>,
    ) -> Result<ConversationSummary, RepositoryFailure> {
        let timestamp = unix_timestamp_ms().ok_or(RepositoryFailure::InvalidState)?;
        let id = ConversationId::new(next_identifier("chat", timestamp))
            .map_err(|_| RepositoryFailure::InvalidState)?;
        let conversation =
            Conversation::new(id, title, timestamp).map_err(|_| RepositoryFailure::InvalidState)?;
        self.repository.create_conversation(&conversation)?;
        Ok(conversation.into())
    }

    pub fn send_message(
        &self,
        conversation_id: &str,
        profile: &ProviderProfile,
        content: &str,
        cancellation: &ConversationCancellation,
    ) -> Result<ConversationMessageItem, ChatGenerationFailure> {
        self.send_message_with_updates(conversation_id, profile, content, cancellation, &mut |_| {})
    }

    /// Sends one message and publishes a DTO snapshot after each successful
    /// persistence transition. The callback runs on the caller's worker thread.
    pub fn send_message_with_updates(
        &self,
        conversation_id: &str,
        profile: &ProviderProfile,
        content: &str,
        cancellation: &ConversationCancellation,
        on_update: &mut dyn FnMut(ConversationProgressUpdate),
    ) -> Result<ConversationMessageItem, ChatGenerationFailure> {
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
        on_update(ConversationProgressUpdate::Message(
            user_message.clone().into(),
        ));

        let context_messages = self
            .repository
            .list_messages(&conversation_id)
            .map_err(ChatGenerationFailure::Persistence)?;
        let context = ContextSnapshot::build(&conversation_id, &context_messages).map_err(
            |error| match error {
                ContextBuildError::LatestMessageExceedsBudget => {
                    ChatGenerationFailure::ContextTooLarge
                }
                _ => ChatGenerationFailure::ContextInvalid,
            },
        )?;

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
        on_update(ConversationProgressUpdate::Message(
            assistant.clone().into(),
        ));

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
                    on_update(ConversationProgressUpdate::TextDelta {
                        message_id: assistant.id().as_str().to_owned(),
                        text: delta.to_owned(),
                    });
                    Ok(())
                });

        match generation {
            Ok(_metadata) => {
                if assistant.text_content().trim().is_empty() {
                    let timestamp = unix_timestamp_ms()
                        .ok_or(ChatGenerationFailure::InvalidMessage)?
                        .max(last_timestamp);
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
                    on_update(ConversationProgressUpdate::Message(
                        assistant.clone().into(),
                    ));
                    return Err(ChatGenerationFailure::IncompleteStream);
                }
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
                on_update(ConversationProgressUpdate::Message(
                    assistant.clone().into(),
                ));
                Ok(assistant.into())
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
                        on_update(ConversationProgressUpdate::Message(
                            assistant.clone().into(),
                        ));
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
                        on_update(ConversationProgressUpdate::Message(
                            assistant.clone().into(),
                        ));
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
        assert_eq!(snapshot.total_characters(), 23);
    }

    #[derive(Clone, Copy)]
    enum FakeGenerationBehavior {
        Complete,
        FailAfterPartial,
        CancelAfterPartial,
        CompleteWithoutContent,
    }

    #[derive(Default)]
    struct MemoryConversationRepository {
        conversations: Vec<Conversation>,
        messages: Vec<Message>,
    }

    impl ConversationRepository for MemoryConversationRepository {
        fn create_conversation(
            &mut self,
            conversation: &Conversation,
        ) -> Result<(), RepositoryFailure> {
            if self
                .conversations
                .iter()
                .any(|stored| stored.id() == conversation.id())
            {
                return Err(RepositoryFailure::Conflict);
            }
            self.conversations.push(conversation.clone());
            Ok(())
        }

        fn find_conversation(
            &self,
            id: &ConversationId,
        ) -> Result<Option<Conversation>, RepositoryFailure> {
            Ok(self
                .conversations
                .iter()
                .find(|conversation| conversation.id() == id)
                .cloned())
        }

        fn list_conversations(&self) -> Result<Vec<Conversation>, RepositoryFailure> {
            Ok(self.conversations.clone())
        }

        fn delete_conversation(&mut self, id: &ConversationId) -> Result<bool, RepositoryFailure> {
            if self.messages.iter().any(|message| {
                message.conversation_id() == id && message.status() == MessageStatus::Streaming
            }) {
                return Err(RepositoryFailure::Conflict);
            }
            let previous_len = self.conversations.len();
            self.conversations
                .retain(|conversation| conversation.id() != id);
            let deleted = self.conversations.len() != previous_len;
            if deleted {
                self.messages
                    .retain(|message| message.conversation_id() != id);
            }
            Ok(deleted)
        }

        fn rename_conversation(
            &mut self,
            conversation: &Conversation,
        ) -> Result<bool, RepositoryFailure> {
            let Some(stored) = self
                .conversations
                .iter_mut()
                .find(|stored| stored.id() == conversation.id())
            else {
                return Ok(false);
            };
            *stored = conversation.clone();
            Ok(true)
        }

        fn list_messages(
            &self,
            conversation_id: &ConversationId,
        ) -> Result<Vec<Message>, RepositoryFailure> {
            let mut messages = self
                .messages
                .iter()
                .filter(|message| message.conversation_id() == conversation_id)
                .cloned()
                .collect::<Vec<_>>();
            messages.sort_by_key(Message::sequence);
            Ok(messages)
        }

        fn insert_message(&mut self, message: &Message) -> Result<(), RepositoryFailure> {
            if !self
                .conversations
                .iter()
                .any(|conversation| conversation.id() == message.conversation_id())
            {
                return Err(RepositoryFailure::InvalidState);
            }
            if self.messages.iter().any(|stored| {
                stored.id() == message.id()
                    || (stored.conversation_id() == message.conversation_id()
                        && stored.sequence() == message.sequence())
            }) {
                return Err(RepositoryFailure::Conflict);
            }
            self.messages.push(message.clone());
            Ok(())
        }

        fn update_message(&mut self, message: &Message) -> Result<bool, RepositoryFailure> {
            let Some(stored) = self
                .messages
                .iter_mut()
                .find(|stored| stored.id() == message.id())
            else {
                return Ok(false);
            };
            if stored.conversation_id() != message.conversation_id()
                || stored.sequence() != message.sequence()
                || stored.status() != MessageStatus::Streaming
            {
                return Err(RepositoryFailure::Conflict);
            }
            *stored = message.clone();
            Ok(true)
        }

        fn recover_interrupted_messages(
            &mut self,
            timestamp_unix_ms: i64,
        ) -> Result<usize, RepositoryFailure> {
            let mut recovered = 0;
            for message in &mut self.messages {
                if message.status() == MessageStatus::Streaming {
                    message
                        .fail(timestamp_unix_ms)
                        .map_err(|_| RepositoryFailure::InvalidState)?;
                    recovered += 1;
                }
            }
            Ok(recovered)
        }
    }

    struct FakeChatGenerationAdapter {
        behavior: FakeGenerationBehavior,
        observed_context: Arc<Mutex<Vec<String>>>,
    }

    impl ChatGenerationAdapter for FakeChatGenerationAdapter {
        fn generate_stream(
            &self,
            _profile: &ProviderProfile,
            context: &ContextSnapshot,
            cancellation: &ConversationCancellation,
            on_delta: &mut dyn FnMut(&str) -> Result<(), ChatGenerationFailure>,
        ) -> Result<ChatCompletionMetadata, ChatGenerationFailure> {
            let mut observed = self
                .observed_context
                .lock()
                .map_err(|_| ChatGenerationFailure::Persistence(RepositoryFailure::Unavailable))?;
            *observed = context
                .messages()
                .iter()
                .map(|message| message.content().to_owned())
                .collect();
            drop(observed);

            match self.behavior {
                FakeGenerationBehavior::Complete => {
                    on_delta("res")?;
                    on_delta("ponse")?;
                    Ok(ChatCompletionMetadata {
                        model: "fixture-model".to_owned(),
                        done_reason: Some("stop".to_owned()),
                    })
                }
                FakeGenerationBehavior::FailAfterPartial => {
                    on_delta("partial")?;
                    Err(ChatGenerationFailure::IncompleteStream)
                }
                FakeGenerationBehavior::CancelAfterPartial => {
                    on_delta("partial")?;
                    cancellation.request();
                    Err(ChatGenerationFailure::Cancelled)
                }
                FakeGenerationBehavior::CompleteWithoutContent => Ok(ChatCompletionMetadata {
                    model: "fixture-model".to_owned(),
                    done_reason: Some("stop".to_owned()),
                }),
            }
        }
    }

    fn ready_test_profile() -> ProviderProfile {
        let mut profile = ProviderProfile::new_awaiting_connection_test(
            capri_domain::ProfileId::new("profile-1").unwrap(),
            "Fixture profile",
            capri_domain::ProviderModelKey::new(
                capri_domain::ProviderId::new("ollama").unwrap(),
                capri_domain::ModelId::new("fixture-model").unwrap(),
            ),
            capri_domain::ProviderEndpoint::parse("http://127.0.0.1:11434").unwrap(),
            None,
            30,
        )
        .unwrap()
        .with_model_digest(Some(format!("sha256:{}", "a".repeat(64))))
        .unwrap();
        profile.mark_ready_after_verified_connection().unwrap();
        profile
    }

    fn service_with_fake_adapter(
        behavior: FakeGenerationBehavior,
    ) -> (
        ConversationRepositoryHandle,
        ConversationService,
        Arc<Mutex<Vec<String>>>,
    ) {
        let repository = ConversationRepositoryHandle::new(MemoryConversationRepository::default());
        repository.create_conversation(&conversation()).unwrap();
        let observed_context = Arc::new(Mutex::new(Vec::new()));
        let adapter = FakeChatGenerationAdapter {
            behavior,
            observed_context: observed_context.clone(),
        };
        (
            repository.clone(),
            ConversationService::new(repository, Arc::new(adapter)),
            observed_context,
        )
    }

    #[test]
    fn service_renames_a_conversation_and_rejects_invalid_titles() {
        let (repository, service, _) = service_with_fake_adapter(FakeGenerationBehavior::Complete);

        assert!(
            service
                .rename_conversation("chat-1", "Projeto Capri")
                .unwrap()
        );
        let renamed = repository
            .find_conversation(&ConversationId::new("chat-1").unwrap())
            .unwrap()
            .unwrap();
        assert_eq!(renamed.title(), "Projeto Capri");

        assert_eq!(
            service.rename_conversation("chat-1", "  "),
            Err(RepositoryFailure::InvalidState)
        );
        assert_eq!(
            repository
                .find_conversation(&ConversationId::new("chat-1").unwrap())
                .unwrap()
                .unwrap()
                .title(),
            "Projeto Capri"
        );
        assert!(
            !service
                .rename_conversation("missing-conversation", "Outro nome")
                .unwrap()
        );
    }

    #[test]
    fn service_deletes_a_conversation_and_its_messages() {
        let (repository, service, _) = service_with_fake_adapter(FakeGenerationBehavior::Complete);
        repository
            .insert_message(
                &Message::user(
                    MessageId::new("message-to-delete").unwrap(),
                    ConversationId::new("chat-1").unwrap(),
                    1,
                    "private history",
                    101,
                )
                .unwrap(),
            )
            .unwrap();

        assert!(service.delete_conversation("chat-1").unwrap());
        assert!(
            repository
                .find_conversation(&ConversationId::new("chat-1").unwrap())
                .unwrap()
                .is_none()
        );
        assert!(
            repository
                .list_messages(&ConversationId::new("chat-1").unwrap())
                .unwrap()
                .is_empty()
        );
        assert!(!service.delete_conversation("chat-1").unwrap());
        assert_eq!(
            service.delete_conversation(" "),
            Err(RepositoryFailure::InvalidState)
        );
    }

    #[test]
    fn service_persists_user_and_completed_assistant_in_sequence() {
        let (repository, service, observed_context) =
            service_with_fake_adapter(FakeGenerationBehavior::Complete);
        let response = service
            .send_message(
                "chat-1",
                &ready_test_profile(),
                "hello",
                &ConversationCancellation::new(),
            )
            .unwrap();
        let messages = repository
            .list_messages(&ConversationId::new("chat-1").unwrap())
            .unwrap();

        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].sequence(), 1);
        assert_eq!(messages[0].role(), MessageRole::User);
        assert_eq!(messages[0].text_content(), "hello");
        assert_eq!(messages[0].status(), MessageStatus::Completed);
        assert_eq!(messages[1].sequence(), 2);
        assert_eq!(messages[1].role(), MessageRole::Assistant);
        assert_eq!(messages[1].text_content(), "response");
        assert_eq!(messages[1].status(), MessageStatus::Completed);
        assert_eq!(response.status, ConversationMessageStatus::Completed);
        assert_eq!(*observed_context.lock().unwrap(), vec!["hello".to_owned()]);
    }

    #[test]
    fn service_publishes_snapshots_only_after_each_persisted_transition() {
        let (_repository, service, _) = service_with_fake_adapter(FakeGenerationBehavior::Complete);
        let mut updates = Vec::new();

        let response = service
            .send_message_with_updates(
                "chat-1",
                &ready_test_profile(),
                "hello",
                &ConversationCancellation::new(),
                &mut |message| updates.push(message),
            )
            .unwrap();

        assert_eq!(response.status, ConversationMessageStatus::Completed);
        assert_eq!(updates.len(), 5);
        let assistant_id = match &updates[1] {
            ConversationProgressUpdate::Message(message) => {
                assert_eq!(message.role, ConversationMessageRole::Assistant);
                assert_eq!(message.status, ConversationMessageStatus::Streaming);
                assert!(message.content.is_empty());
                message.id.clone()
            }
            other => panic!("expected initial assistant snapshot, received {other:?}"),
        };
        match &updates[0] {
            ConversationProgressUpdate::Message(message) => {
                assert_eq!(message.role, ConversationMessageRole::User);
                assert_eq!(message.status, ConversationMessageStatus::Completed);
                assert_eq!(message.content, "hello");
            }
            other => panic!("expected persisted user snapshot, received {other:?}"),
        }
        assert!(matches!(
            &updates[2],
            ConversationProgressUpdate::TextDelta { message_id, text }
                if message_id == &assistant_id && text == "res"
        ));
        assert!(matches!(
            &updates[3],
            ConversationProgressUpdate::TextDelta { message_id, text }
                if message_id == &assistant_id && text == "ponse"
        ));
        match &updates[4] {
            ConversationProgressUpdate::Message(message) => {
                assert_eq!(message.id, assistant_id);
                assert_eq!(message.status, ConversationMessageStatus::Completed);
                assert_eq!(message.content, "response");
            }
            other => panic!("expected completed assistant snapshot, received {other:?}"),
        }
    }

    #[test]
    fn service_preserves_partial_response_as_failed_after_provider_error() {
        let (repository, service, _) =
            service_with_fake_adapter(FakeGenerationBehavior::FailAfterPartial);
        let result = service.send_message(
            "chat-1",
            &ready_test_profile(),
            "hello",
            &ConversationCancellation::new(),
        );
        assert_eq!(result, Err(ChatGenerationFailure::IncompleteStream));

        let messages = repository
            .list_messages(&ConversationId::new("chat-1").unwrap())
            .unwrap();
        assert_eq!(messages[1].status(), MessageStatus::Failed);
        assert_eq!(messages[1].text_content(), "partial");
    }

    #[test]
    fn service_persists_cancelled_partial_response_without_completing_it() {
        let (repository, service, _) =
            service_with_fake_adapter(FakeGenerationBehavior::CancelAfterPartial);
        let cancellation = ConversationCancellation::new();
        let result = service.send_message("chat-1", &ready_test_profile(), "hello", &cancellation);
        assert_eq!(result, Err(ChatGenerationFailure::Cancelled));
        assert!(cancellation.is_requested());

        let messages = repository
            .list_messages(&ConversationId::new("chat-1").unwrap())
            .unwrap();
        assert_eq!(messages[1].status(), MessageStatus::Cancelled);
        assert_eq!(messages[1].text_content(), "partial");
    }

    #[test]
    fn service_rejects_empty_success_and_persists_failed_state() {
        let (repository, service, _) =
            service_with_fake_adapter(FakeGenerationBehavior::CompleteWithoutContent);
        let result = service.send_message(
            "chat-1",
            &ready_test_profile(),
            "hello",
            &ConversationCancellation::new(),
        );
        assert_eq!(result, Err(ChatGenerationFailure::IncompleteStream));

        let messages = repository
            .list_messages(&ConversationId::new("chat-1").unwrap())
            .unwrap();
        assert_eq!(messages[1].status(), MessageStatus::Failed);
        assert!(messages[1].text_content().is_empty());
    }

    #[test]
    fn service_rejects_empty_user_message_without_persisting_it() {
        let (repository, service, _) = service_with_fake_adapter(FakeGenerationBehavior::Complete);
        let result = service.send_message(
            "chat-1",
            &ready_test_profile(),
            "   ",
            &ConversationCancellation::new(),
        );
        assert_eq!(result, Err(ChatGenerationFailure::InvalidMessage));
        assert!(
            repository
                .list_messages(&ConversationId::new("chat-1").unwrap())
                .unwrap()
                .is_empty()
        );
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
    fn context_budget_truncates_oldest_completed_messages_and_keeps_latest() {
        let chat = conversation();
        let messages = [
            user("older-1", 1, "oldest content"),
            user("older-2", 2, "older content"),
            user("latest", 3, "latest"),
        ];
        let snapshot = ContextSnapshot::build_with_token_budget(chat.id(), &messages, 25).unwrap();

        assert_eq!(snapshot.included_message_ids(), &["latest".to_owned()]);
        assert_eq!(
            snapshot.truncated_message_ids(),
            &["older-1".to_owned(), "older-2".to_owned()]
        );
        assert_eq!(snapshot.input_token_upper_bound(), 22);
        assert_eq!(snapshot.input_token_budget(), 25);
    }

    #[test]
    fn context_budget_rejects_a_latest_message_that_cannot_fit() {
        let chat = conversation();
        let too_large = user("latest-large", 1, "this message is larger than the budget");
        assert_eq!(
            ContextSnapshot::build_with_token_budget(chat.id(), &[too_large], 20),
            Err(ContextBuildError::LatestMessageExceedsBudget)
        );
    }

    #[test]
    fn context_budget_counts_utf8_bytes_and_message_framing_reserve() {
        let chat = conversation();
        let unicode = user("unicode", 1, "ação 🚀");
        let snapshot = ContextSnapshot::build_with_token_budget(chat.id(), &[unicode], 64).unwrap();
        assert_eq!(snapshot.input_token_upper_bound(), "ação 🚀".len() + 16);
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
