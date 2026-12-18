//! Streaming chat adapter for a local Ollama instance.
//!
//! The endpoint is restricted to loopback, profile/model identity is rechecked
//! before transmitting chat content, and only a terminal done=true event
//! allows the application to complete the assistant message.

use crate::ollama_local_provider_adapter::{OllamaLocalProviderAdapter, connect_local_endpoint};
use capri_application::conversation::{
    ChatCompletionMetadata, ChatGenerationAdapter, ChatGenerationFailure, ContextSnapshot,
    ConversationCancellation,
};
use capri_application::provider_gateway::{ProviderFailure, ProviderFailureKind};
use capri_domain::{ProviderEndpoint, ProviderProfile, ProviderProfileState};
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

const OLLAMA_PROVIDER_ID: &str = "ollama";
const IO_POLL_INTERVAL: Duration = Duration::from_millis(100);
const MAX_HTTP_HEADER_BYTES: usize = 64 * 1024;
const MAX_CHAT_STREAM_BYTES: usize = 16 * 1024 * 1024;
const MAX_NDJSON_LINE_BYTES: usize = 1024 * 1024;

#[derive(Debug, Default)]
pub struct OllamaChatGenerationAdapter {
    identity: OllamaLocalProviderAdapter,
}

impl OllamaChatGenerationAdapter {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ChatGenerationAdapter for OllamaChatGenerationAdapter {
    fn generate_stream(
        &self,
        profile: &ProviderProfile,
        context: &ContextSnapshot,
        cancellation: &ConversationCancellation,
        on_delta: &mut dyn FnMut(&str) -> Result<(), ChatGenerationFailure>,
    ) -> Result<ChatCompletionMetadata, ChatGenerationFailure> {
        if cancellation.is_requested() {
            return Err(ChatGenerationFailure::Cancelled);
        }
        if profile.state() != ProviderProfileState::Ready
            || profile.key().provider_id().as_str() != OLLAMA_PROVIDER_ID
            || profile.secret_reference().is_some()
            || context.messages().is_empty()
        {
            return Err(ChatGenerationFailure::InvalidProfile);
        }
        let model_id = profile.key().model_id().as_str();
        let expected_digest = profile
            .model_digest()
            .ok_or(ChatGenerationFailure::InvalidProfile)?;
        let timeout = Duration::from_secs(u64::from(profile.request_timeout_seconds()));
        let deadline = Instant::now()
            .checked_add(timeout)
            .ok_or(ChatGenerationFailure::IncompleteStream)?;

        self.identity
            .verify_profile_digest(profile.endpoint(), model_id, expected_digest, deadline)
            .map_err(ChatGenerationFailure::Provider)?;
        if cancellation.is_requested() {
            return Err(ChatGenerationFailure::Cancelled);
        }

        let messages = context
            .messages()
            .iter()
            .map(|message| {
                let role = match message.role() {
                    capri_domain::conversations::MessageRole::User => "user",
                    capri_domain::conversations::MessageRole::Assistant => "assistant",
                };
                json!({"role": role, "content": message.content()})
            })
            .collect::<Vec<_>>();
        let request_body = serde_json::to_vec(&json!({
            "model": model_id,
            "messages": messages,
            "stream": true
        }))
        .map_err(|_| {
            ChatGenerationFailure::Provider(ProviderFailure::new(
                ProviderFailureKind::Internal,
                false,
            ))
        })?;

        let (mut stream, host_header) = connect_local_endpoint(profile.endpoint(), deadline)
            .map_err(ChatGenerationFailure::Provider)?;
        if cancellation.is_requested() {
            return Err(ChatGenerationFailure::Cancelled);
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(ChatGenerationFailure::Provider(ProviderFailure::new(
                ProviderFailureKind::Timeout,
                false,
            )));
        }
        stream.set_write_timeout(Some(remaining)).map_err(|_| {
            ChatGenerationFailure::Provider(ProviderFailure::new(
                ProviderFailureKind::Network,
                true,
            ))
        })?;
        let request = format!(
            "POST /api/chat HTTP/1.1\r\nHost: {host_header}\r\nAccept: application/x-ndjson\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            request_body.len()
        );
        stream
            .write_all(request.as_bytes())
            .and_then(|_| stream.write_all(&request_body))
            .map_err(|error| {
                if error.kind() == std::io::ErrorKind::TimedOut {
                    ChatGenerationFailure::Provider(ProviderFailure::new(
                        ProviderFailureKind::Timeout,
                        false,
                    ))
                } else {
                    ChatGenerationFailure::Provider(ProviderFailure::new(
                        ProviderFailureKind::Network,
                        true,
                    ))
                }
            })?;

        let (status, headers, mut buffer) = read_http_headers(&mut stream, deadline, cancellation)?;
        if !(200..300).contains(&status) {
            return Err(ChatGenerationFailure::Provider(http_status_failure(status)));
        }

        let mut state = StreamState::default();
        if header_is_chunked(&headers) {
            read_chunked_body(
                &mut stream,
                &mut buffer,
                deadline,
                cancellation,
                &mut state,
                on_delta,
            )?;
        } else if let Some(length) = content_length(&headers) {
            if length > MAX_CHAT_STREAM_BYTES {
                return Err(ChatGenerationFailure::Provider(ProviderFailure::new(
                    ProviderFailureKind::Validation,
                    false,
                )));
            }
            read_fixed_body(
                &mut stream,
                &mut buffer,
                length,
                deadline,
                cancellation,
                &mut state,
                on_delta,
            )?;
        } else {
            read_until_eof(
                &mut stream,
                &mut buffer,
                deadline,
                cancellation,
                &mut state,
                on_delta,
            )?;
        }

        if let Some(completion) = state.completion.clone() {
            return Ok(completion);
        }
        if cancellation.is_requested() {
            return Err(ChatGenerationFailure::Cancelled);
        }
        Err(ChatGenerationFailure::IncompleteStream)
    }
}

#[derive(Default)]
struct StreamState {
    completion: Option<ChatCompletionMetadata>,
    line: Vec<u8>,
    total_bytes: usize,
}

fn read_http_headers(
    stream: &mut TcpStream,
    deadline: Instant,
    cancellation: &ConversationCancellation,
) -> Result<(u16, String, Vec<u8>), ChatGenerationFailure> {
    let mut response = Vec::new();
    let header_end = loop {
        if cancellation.is_requested() {
            return Err(ChatGenerationFailure::Cancelled);
        }
        if let Some(position) = find_subsequence(&response, b"\r\n\r\n") {
            break position;
        }
        if response.len() > MAX_HTTP_HEADER_BYTES {
            return Err(ChatGenerationFailure::Provider(ProviderFailure::new(
                ProviderFailureKind::Validation,
                false,
            )));
        }
        if !read_more(stream, &mut response, deadline, cancellation)? {
            return Err(ChatGenerationFailure::IncompleteStream);
        }
    };
    let header = std::str::from_utf8(&response[..header_end]).map_err(|_| validation_failure())?;
    let status = header
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|value| value.parse::<u16>().ok())
        .ok_or_else(validation_failure)?;
    let body = response[(header_end + 4)..].to_vec();
    Ok((status, header.to_owned(), body))
}

fn read_chunked_body(
    stream: &mut TcpStream,
    buffer: &mut Vec<u8>,
    deadline: Instant,
    cancellation: &ConversationCancellation,
    state: &mut StreamState,
    on_delta: &mut dyn FnMut(&str) -> Result<(), ChatGenerationFailure>,
) -> Result<(), ChatGenerationFailure> {
    loop {
        let size_line = read_crlf_line(stream, buffer, deadline, cancellation)?
            .ok_or(ChatGenerationFailure::IncompleteStream)?;
        let size_text = std::str::from_utf8(&size_line).map_err(|_| validation_failure())?;
        let size =
            usize::from_str_radix(size_text.split(';').next().unwrap_or_default().trim(), 16)
                .map_err(|_| validation_failure())?;
        if size == 0 {
            loop {
                let trailer = read_crlf_line(stream, buffer, deadline, cancellation)?
                    .ok_or(ChatGenerationFailure::IncompleteStream)?;
                if trailer.is_empty() {
                    break;
                }
            }
            break;
        }
        state.total_bytes = state
            .total_bytes
            .checked_add(size)
            .filter(|total| *total <= MAX_CHAT_STREAM_BYTES)
            .ok_or_else(validation_failure)?;

        let mut remaining = size;
        while remaining > 0 {
            if cancellation.is_requested() {
                return Err(ChatGenerationFailure::Cancelled);
            }
            if buffer.is_empty() && !read_more(stream, buffer, deadline, cancellation)? {
                return Err(ChatGenerationFailure::IncompleteStream);
            }
            let count = remaining.min(buffer.len());
            let chunk = buffer.drain(..count).collect::<Vec<_>>();
            remaining -= count;
            feed_ndjson(&chunk, state, cancellation, on_delta)?;
            if state.completion.is_some() {
                return Ok(());
            }
        }
        let terminator = read_exact_bytes(stream, buffer, 2, deadline, cancellation)?
            .ok_or(ChatGenerationFailure::IncompleteStream)?;
        if terminator.as_slice() != b"\r\n" {
            return Err(validation_failure());
        }
    }
    flush_final_line(state, cancellation, on_delta)
}

fn read_fixed_body(
    stream: &mut TcpStream,
    buffer: &mut Vec<u8>,
    length: usize,
    deadline: Instant,
    cancellation: &ConversationCancellation,
    state: &mut StreamState,
    on_delta: &mut dyn FnMut(&str) -> Result<(), ChatGenerationFailure>,
) -> Result<(), ChatGenerationFailure> {
    let mut remaining = length.saturating_sub(buffer.len());
    if buffer.len() > length {
        buffer.truncate(length);
    }
    let initial = std::mem::take(buffer);
    state.total_bytes = initial.len();
    feed_ndjson(&initial, state, cancellation, on_delta)?;
    if state.completion.is_some() {
        return Ok(());
    }
    while remaining > 0 {
        if cancellation.is_requested() {
            return Err(ChatGenerationFailure::Cancelled);
        }
        let mut chunk = Vec::new();
        if !read_more(stream, &mut chunk, deadline, cancellation)? {
            return Err(ChatGenerationFailure::IncompleteStream);
        }
        let count = remaining.min(chunk.len());
        state.total_bytes = state
            .total_bytes
            .checked_add(count)
            .filter(|total| *total <= MAX_CHAT_STREAM_BYTES)
            .ok_or_else(validation_failure)?;
        feed_ndjson(&chunk[..count], state, cancellation, on_delta)?;
        if state.completion.is_some() {
            return Ok(());
        }
        remaining -= count;
    }
    flush_final_line(state, cancellation, on_delta)
}

fn read_until_eof(
    stream: &mut TcpStream,
    buffer: &mut Vec<u8>,
    deadline: Instant,
    cancellation: &ConversationCancellation,
    state: &mut StreamState,
    on_delta: &mut dyn FnMut(&str) -> Result<(), ChatGenerationFailure>,
) -> Result<(), ChatGenerationFailure> {
    let initial = std::mem::take(buffer);
    state.total_bytes = initial.len();
    feed_ndjson(&initial, state, cancellation, on_delta)?;
    if state.completion.is_some() {
        return Ok(());
    }
    loop {
        if cancellation.is_requested() {
            return Err(ChatGenerationFailure::Cancelled);
        }
        let mut chunk = Vec::new();
        if !read_more(stream, &mut chunk, deadline, cancellation)? {
            break;
        }
        state.total_bytes = state
            .total_bytes
            .checked_add(chunk.len())
            .filter(|total| *total <= MAX_CHAT_STREAM_BYTES)
            .ok_or_else(validation_failure)?;
        feed_ndjson(&chunk, state, cancellation, on_delta)?;
        if state.completion.is_some() {
            return Ok(());
        }
    }
    flush_final_line(state, cancellation, on_delta)
}

fn read_crlf_line(
    stream: &mut TcpStream,
    buffer: &mut Vec<u8>,
    deadline: Instant,
    cancellation: &ConversationCancellation,
) -> Result<Option<Vec<u8>>, ChatGenerationFailure> {
    loop {
        if cancellation.is_requested() {
            return Err(ChatGenerationFailure::Cancelled);
        }
        if let Some(position) = find_subsequence(buffer, b"\r\n") {
            let mut line = buffer.drain(..position + 2).collect::<Vec<_>>();
            line.truncate(position);
            return Ok(Some(line));
        }
        if buffer.len() > 8192 {
            return Err(validation_failure());
        }
        if !read_more(stream, buffer, deadline, cancellation)? {
            return Ok(None);
        }
    }
}

fn read_exact_bytes(
    stream: &mut TcpStream,
    buffer: &mut Vec<u8>,
    length: usize,
    deadline: Instant,
    cancellation: &ConversationCancellation,
) -> Result<Option<Vec<u8>>, ChatGenerationFailure> {
    while buffer.len() < length {
        if cancellation.is_requested() {
            return Err(ChatGenerationFailure::Cancelled);
        }
        if !read_more(stream, buffer, deadline, cancellation)? {
            return Ok(None);
        }
    }
    Ok(Some(buffer.drain(..length).collect()))
}

fn read_more(
    stream: &mut TcpStream,
    buffer: &mut Vec<u8>,
    deadline: Instant,
    cancellation: &ConversationCancellation,
) -> Result<bool, ChatGenerationFailure> {
    if cancellation.is_requested() {
        return Err(ChatGenerationFailure::Cancelled);
    }
    let remaining = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        return Err(ChatGenerationFailure::Provider(ProviderFailure::new(
            ProviderFailureKind::Timeout,
            false,
        )));
    }
    stream
        .set_read_timeout(Some(remaining.min(IO_POLL_INTERVAL)))
        .map_err(|_| network_failure())?;
    let mut chunk = [0_u8; 8192];
    match stream.read(&mut chunk) {
        Ok(0) => Ok(false),
        Ok(read) => {
            buffer.extend_from_slice(&chunk[..read]);
            Ok(true)
        }
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::TimedOut
                    | std::io::ErrorKind::WouldBlock
                    | std::io::ErrorKind::Interrupted
            ) =>
        {
            if deadline.saturating_duration_since(Instant::now()).is_zero() {
                Err(ChatGenerationFailure::Provider(ProviderFailure::new(
                    ProviderFailureKind::Timeout,
                    false,
                )))
            } else {
                Ok(true)
            }
        }
        Err(_) => Err(network_failure()),
    }
}

fn feed_ndjson(
    bytes: &[u8],
    state: &mut StreamState,
    cancellation: &ConversationCancellation,
    on_delta: &mut dyn FnMut(&str) -> Result<(), ChatGenerationFailure>,
) -> Result<(), ChatGenerationFailure> {
    for byte in bytes {
        if *byte == b'\n' {
            if state.line.last() == Some(&b'\r') {
                state.line.pop();
            }
            let line = std::mem::take(&mut state.line);
            process_event(&line, state, cancellation, on_delta)?;
        } else {
            state.line.push(*byte);
            if state.line.len() > MAX_NDJSON_LINE_BYTES {
                return Err(validation_failure());
            }
        }
    }
    Ok(())
}

fn flush_final_line(
    state: &mut StreamState,
    cancellation: &ConversationCancellation,
    on_delta: &mut dyn FnMut(&str) -> Result<(), ChatGenerationFailure>,
) -> Result<(), ChatGenerationFailure> {
    if !state.line.is_empty() {
        let line = std::mem::take(&mut state.line);
        process_event(&line, state, cancellation, on_delta)?;
    }
    Ok(())
}

fn process_event(
    line: &[u8],
    state: &mut StreamState,
    cancellation: &ConversationCancellation,
    on_delta: &mut dyn FnMut(&str) -> Result<(), ChatGenerationFailure>,
) -> Result<(), ChatGenerationFailure> {
    if cancellation.is_requested() {
        return Err(ChatGenerationFailure::Cancelled);
    }
    if line.iter().all(u8::is_ascii_whitespace) {
        return Ok(());
    }
    let value: Value = serde_json::from_slice(line).map_err(|_| validation_failure())?;
    if value.get("error").and_then(Value::as_str).is_some() {
        return Err(ChatGenerationFailure::Provider(ProviderFailure::new(
            ProviderFailureKind::Provider,
            false,
        )));
    }
    if state.completion.is_some() {
        return Err(validation_failure());
    }
    if let Some(content) = value
        .get("message")
        .and_then(|message| message.get("content"))
        .and_then(Value::as_str)
        .filter(|content| !content.is_empty())
    {
        on_delta(content)?;
    }
    if value.get("done").and_then(Value::as_bool) == Some(true) {
        state.completion = Some(ChatCompletionMetadata {
            model: value
                .get("model")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            done_reason: value
                .get("done_reason")
                .and_then(Value::as_str)
                .map(str::to_owned),
        });
    }
    Ok(())
}

fn header_is_chunked(headers: &str) -> bool {
    headers.lines().any(|line| {
        let Some((name, value)) = line.split_once(':') else {
            return false;
        };
        name.eq_ignore_ascii_case("transfer-encoding")
            && value.to_ascii_lowercase().contains("chunked")
    })
}

fn content_length(headers: &str) -> Option<usize> {
    headers.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.eq_ignore_ascii_case("content-length")
            .then(|| value.trim().parse::<usize>().ok())
            .flatten()
    })
}

fn find_subsequence(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn http_status_failure(status: u16) -> ProviderFailure {
    let kind = match status {
        401 => ProviderFailureKind::Authentication,
        403 => ProviderFailureKind::Authorization,
        429 => ProviderFailureKind::RateLimit,
        400..=499 => ProviderFailureKind::Validation,
        500..=599 => ProviderFailureKind::Provider,
        _ => ProviderFailureKind::Provider,
    };
    ProviderFailure::new(kind, status == 429 || status >= 500)
}

fn validation_failure() -> ChatGenerationFailure {
    ChatGenerationFailure::Provider(ProviderFailure::new(ProviderFailureKind::Validation, false))
}

fn network_failure() -> ChatGenerationFailure {
    ChatGenerationFailure::Provider(ProviderFailure::new(ProviderFailureKind::Network, true))
}
