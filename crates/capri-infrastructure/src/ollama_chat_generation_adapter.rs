//! Streaming chat adapter for a local Ollama instance.
//!
//! The endpoint is restricted to loopback, profile/model identity is rechecked
//! before transmitting chat content, and only a terminal done=true event
//! allows the application to complete the assistant message.

use crate::ollama_local_provider_adapter::OllamaLocalProviderAdapter;
use capri_application::conversation::{
    ChatCompletionMetadata, ChatGenerationAdapter, ChatGenerationFailure, ContextSnapshot,
    ConversationCancellation, DEFAULT_CONTEXT_WINDOW_TOKENS, DEFAULT_RESPONSE_TOKEN_RESERVE,
};
use capri_application::provider_gateway::{ProviderFailure, ProviderFailureKind};
use capri_domain::{ProviderProfile, ProviderProfileState};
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
            "stream": true,
            "options": {
                "num_ctx": DEFAULT_CONTEXT_WINDOW_TOKENS,
                "num_predict": DEFAULT_RESPONSE_TOKEN_RESERVE
            }
        }))
        .map_err(|_| {
            ChatGenerationFailure::Provider(ProviderFailure::new(
                ProviderFailureKind::Internal,
                false,
            ))
        })?;

        let (mut stream, host_header) =
            OllamaLocalProviderAdapter::connect_local_endpoint(profile.endpoint(), deadline)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sqlite_conversation_repository::SqliteConversationRepository;
    use capri_application::conversation::{
        ChatGenerationFailure, ConversationProgressUpdate, ConversationRepository,
        ConversationRepositoryHandle, ConversationService,
    };
    use capri_domain::conversations::{
        ConversationId, Message, MessageId, MessageRole, MessageStatus,
    };
    use capri_domain::{
        ModelId, ProfileId, ProviderEndpoint, ProviderId, ProviderModelKey, ProviderProfile,
    };
    use std::io::{BufRead, BufReader};
    use std::net::{Ipv4Addr, TcpListener};
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::thread::{self, JoinHandle};
    use std::time::{SystemTime, UNIX_EPOCH};

    const MODEL: &str = "qwen3.5:2b";
    const MODEL_HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    fn fixture_context() -> ContextSnapshot {
        let conversation_id = ConversationId::new("chat-transport-test").unwrap();
        let user = Message::user(
            MessageId::new("user-transport-test").unwrap(),
            conversation_id.clone(),
            1,
            "pergunta atual",
            100,
        )
        .unwrap();
        let cancelled_partial = Message::restored(
            MessageId::new("assistant-partial-test").unwrap(),
            conversation_id.clone(),
            2,
            MessageRole::Assistant,
            "conteúdo parcial que não pode ir para o contexto",
            MessageStatus::Cancelled,
            101,
            102,
        )
        .unwrap();
        ContextSnapshot::build(&conversation_id, &[user, cancelled_partial]).unwrap()
    }

    fn ready_profile(endpoint: ProviderEndpoint) -> ProviderProfile {
        let mut profile = ProviderProfile::new_awaiting_connection_test(
            ProfileId::new("profile-chat-test").unwrap(),
            "Ollama de teste",
            ProviderModelKey::new(
                ProviderId::new(OLLAMA_PROVIDER_ID).unwrap(),
                ModelId::new(MODEL).unwrap(),
            ),
            endpoint,
            None,
            10,
        )
        .unwrap()
        .with_model_digest(Some(format!("sha256:{MODEL_HASH}")))
        .unwrap();
        profile.mark_ready_after_verified_connection().unwrap();
        profile
    }

    fn loopback_endpoint() -> (ProviderEndpoint, TcpListener) {
        let listener =
            TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("fake Ollama listener should bind");
        let address = listener.local_addr().unwrap();
        let endpoint = ProviderEndpoint::parse(format!("http://{address}")).unwrap();
        (endpoint, listener)
    }

    fn read_request(stream: &TcpStream) -> (String, String) {
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut request_line = String::new();
        reader.read_line(&mut request_line).unwrap();
        let mut content_length = 0usize;
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            if line == "\r\n" || line.is_empty() {
                break;
            }
            if let Some((name, value)) = line.split_once(':')
                && name.eq_ignore_ascii_case("content-length")
            {
                content_length = value.trim().parse().unwrap();
            }
        }
        let mut body = vec![0; content_length];
        reader.read_exact(&mut body).unwrap();
        (
            request_line.trim().to_owned(),
            String::from_utf8(body).unwrap(),
        )
    }

    fn content_length_response(status: u16, body: &str) -> Vec<u8> {
        let reason = if (200..300).contains(&status) {
            "OK"
        } else {
            "Error"
        };
        format!(
            "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .into_bytes()
    }

    fn chunked_response(chunks: &[&[u8]]) -> Vec<u8> {
        let mut response = b"HTTP/1.1 200 OK\r\nContent-Type: application/x-ndjson\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n".to_vec();
        for chunk in chunks {
            response.extend_from_slice(format!("{:X}\r\n", chunk.len()).as_bytes());
            response.extend_from_slice(chunk);
            response.extend_from_slice(b"\r\n");
        }
        response.extend_from_slice(b"0\r\n\r\n");
        response
    }

    fn fake_ollama(
        digest: &str,
        chat_response: Vec<u8>,
    ) -> (ProviderEndpoint, JoinHandle<Vec<(String, String)>>) {
        let (endpoint, listener) = loopback_endpoint();
        let digest = digest.to_owned();
        let worker = thread::spawn(move || {
            let mut requests = Vec::with_capacity(2);
            let (mut identity_stream, _) = listener.accept().unwrap();
            requests.push(read_request(&identity_stream));
            let tags = format!(r#"{{"models":[{{"name":"{MODEL}","digest":"{digest}"}}]}}"#);
            identity_stream
                .write_all(&content_length_response(200, &tags))
                .unwrap();
            identity_stream.flush().unwrap();
            drop(identity_stream);

            let (mut chat_stream, _) = listener.accept().unwrap();
            requests.push(read_request(&chat_stream));
            chat_stream.write_all(&chat_response).unwrap();
            chat_stream.flush().unwrap();
            requests
        });
        (endpoint, worker)
    }

    fn fake_identity_only(digest: &str) -> (ProviderEndpoint, JoinHandle<Vec<(String, String)>>) {
        let (endpoint, listener) = loopback_endpoint();
        let digest = digest.to_owned();
        let worker = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let request = read_request(&stream);
            let tags = format!(r#"{{"models":[{{"name":"{MODEL}","digest":"{digest}"}}]}}"#);
            stream
                .write_all(&content_length_response(200, &tags))
                .unwrap();
            stream.flush().unwrap();
            vec![request]
        });
        (endpoint, worker)
    }

    fn success_events() -> &'static str {
        concat!(
            r#"{"model":"qwen3.5:2b","message":{"role":"assistant","content":"Olá "},"done":false}"#,
            "\n",
            r#"{"model":"qwen3.5:2b","message":{"role":"assistant","content":"mundo"},"done":false}"#,
            "\n",
            r#"{"model":"qwen3.5:2b","done":true,"done_reason":"stop"}"#,
            "\n",
        )
    }

    fn temporary_conversation_database(label: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after Unix epoch")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "capri-ollama-{label}-{}-{nonce}.sqlite3",
            std::process::id()
        ))
    }

    #[test]
    fn end_to_end_stream_persists_and_reopens_sqlite_conversation() {
        let database_path = temporary_conversation_database("completed");
        let (endpoint, worker) =
            fake_ollama(MODEL_HASH, content_length_response(200, success_events()));
        let profile = ready_profile(endpoint);
        let repository = ConversationRepositoryHandle::new(
            SqliteConversationRepository::open(&database_path).unwrap(),
        );
        let service = ConversationService::new(
            repository.clone(),
            Arc::new(OllamaChatGenerationAdapter::new()),
        );
        let conversation = service.create_conversation("Loopback end-to-end").unwrap();
        let cancellation = ConversationCancellation::new();
        let mut updates = Vec::new();

        let result = service.send_message_with_updates(
            &conversation.id,
            &profile,
            "pergunta de integração",
            &cancellation,
            &mut |update| updates.push(update),
        );
        let requests = worker.join().unwrap();

        let completed = result.expect("fake Ollama stream should complete");
        assert_eq!(
            completed.status,
            capri_application::conversation::ConversationMessageStatus::Completed
        );
        assert_eq!(completed.content, "Olá mundo");
        assert_eq!(updates.len(), 5);
        assert!(matches!(
            &updates[2],
            ConversationProgressUpdate::TextDelta { text, .. } if text == "Olá "
        ));
        assert!(matches!(
            &updates[3],
            ConversationProgressUpdate::TextDelta { text, .. } if text == "mundo"
        ));
        let payload: Value = serde_json::from_str(&requests[1].1).unwrap();
        assert_eq!(payload["messages"].as_array().unwrap().len(), 1);
        assert_eq!(payload["messages"][0]["content"], "pergunta de integração");
        drop(service);
        drop(repository);

        let reopened = SqliteConversationRepository::open(&database_path).unwrap();
        let messages = reopened
            .list_messages(&ConversationId::new(conversation.id).unwrap())
            .unwrap();
        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].text_content(), "pergunta de integração");
        assert_eq!(messages[0].status(), MessageStatus::Completed);
        assert_eq!(messages[1].text_content(), "Olá mundo");
        assert_eq!(messages[1].status(), MessageStatus::Completed);
        drop(reopened);
        std::fs::remove_file(database_path).unwrap();
    }

    #[test]
    fn end_to_end_provider_failure_reopens_with_failed_partial_message() {
        let database_path = temporary_conversation_database("failed");
        let body = concat!(
            r#"{"model":"qwen3.5:2b","message":{"role":"assistant","content":"parcial"},"done":false}"#,
            "\n",
            r#"{"error":"private provider detail"}"#,
            "\n",
        );
        let (endpoint, worker) = fake_ollama(MODEL_HASH, content_length_response(200, body));
        let profile = ready_profile(endpoint);
        let repository = ConversationRepositoryHandle::new(
            SqliteConversationRepository::open(&database_path).unwrap(),
        );
        let service = ConversationService::new(
            repository.clone(),
            Arc::new(OllamaChatGenerationAdapter::new()),
        );
        let conversation = service.create_conversation("Failed response").unwrap();
        let result = service.send_message(
            &conversation.id,
            &profile,
            "pergunta que falha",
            &ConversationCancellation::new(),
        );
        worker.join().unwrap();
        assert!(matches!(result, Err(ChatGenerationFailure::Provider(_))));
        drop(service);
        drop(repository);

        let reopened = SqliteConversationRepository::open(&database_path).unwrap();
        let messages = reopened
            .list_messages(&ConversationId::new(conversation.id).unwrap())
            .unwrap();
        assert_eq!(messages.len(), 2);
        assert_eq!(messages[1].status(), MessageStatus::Failed);
        assert_eq!(messages[1].text_content(), "parcial");
        drop(reopened);
        std::fs::remove_file(database_path).unwrap();
    }

    #[test]
    fn end_to_end_cancel_reopens_with_cancelled_partial_message() {
        let database_path = temporary_conversation_database("cancelled");
        let (endpoint, worker) =
            fake_ollama(MODEL_HASH, content_length_response(200, success_events()));
        let profile = ready_profile(endpoint);
        let repository = ConversationRepositoryHandle::new(
            SqliteConversationRepository::open(&database_path).unwrap(),
        );
        let service = ConversationService::new(
            repository.clone(),
            Arc::new(OllamaChatGenerationAdapter::new()),
        );
        let conversation = service.create_conversation("Cancelled response").unwrap();
        let cancellation = ConversationCancellation::new();
        let result = service.send_message_with_updates(
            &conversation.id,
            &profile,
            "pergunta cancelada",
            &cancellation,
            &mut |update| {
                if matches!(update, ConversationProgressUpdate::TextDelta { .. }) {
                    cancellation.request();
                }
            },
        );
        worker.join().unwrap();
        assert!(matches!(result, Err(ChatGenerationFailure::Cancelled)));
        assert!(cancellation.is_requested());
        drop(service);
        drop(repository);

        let reopened = SqliteConversationRepository::open(&database_path).unwrap();
        let messages = reopened
            .list_messages(&ConversationId::new(conversation.id).unwrap())
            .unwrap();
        assert_eq!(messages.len(), 2);
        assert_eq!(messages[1].status(), MessageStatus::Cancelled);
        assert_eq!(messages[1].text_content(), "Olá ");
        drop(reopened);
        std::fs::remove_file(database_path).unwrap();
    }

    #[test]
    fn content_length_stream_sends_only_completed_context_and_emits_deltas() {
        let (endpoint, worker) =
            fake_ollama(MODEL_HASH, content_length_response(200, success_events()));
        let profile = ready_profile(endpoint);
        let context = fixture_context();
        let cancellation = ConversationCancellation::new();
        let mut deltas = Vec::new();

        let result = OllamaChatGenerationAdapter::new().generate_stream(
            &profile,
            &context,
            &cancellation,
            &mut |delta| {
                deltas.push(delta.to_owned());
                Ok(())
            },
        );

        let requests = worker.join().unwrap();
        let completion = result.expect("terminal done=true should complete the stream");
        assert_eq!(completion.model, MODEL);
        assert_eq!(completion.done_reason.as_deref(), Some("stop"));
        assert_eq!(deltas, vec!["Olá ", "mundo"]);
        assert!(requests[0].0.starts_with("GET /api/tags "));
        assert!(requests[1].0.starts_with("POST /api/chat "));
        let payload: Value = serde_json::from_str(&requests[1].1).unwrap();
        assert_eq!(payload["model"], MODEL);
        assert_eq!(payload["stream"], true);
        let messages = payload["messages"].as_array().unwrap();
        assert_eq!(messages.len(), 1);
        assert_eq!(messages[0]["role"], "user");
        assert_eq!(messages[0]["content"], "pergunta atual");
        assert!(!requests[1].1.contains("conteúdo parcial"));
    }

    #[test]
    fn chunked_stream_supports_ndjson_events_split_across_http_chunks() {
        let first = br#"{"model":"qwen3.5:2b","message":{"role":"assistant","content":"res"#;
        let second = br#"posta"},"done":false}"#;
        let third = br#"
{"model":"qwen3.5:2b","done":true,"done_reason":"stop"}
"#;
        let response = chunked_response(&[first, second, third]);
        let (endpoint, worker) = fake_ollama(MODEL_HASH, response);
        let profile = ready_profile(endpoint);
        let cancellation = ConversationCancellation::new();
        let mut deltas = Vec::new();

        let result = OllamaChatGenerationAdapter::new().generate_stream(
            &profile,
            &fixture_context(),
            &cancellation,
            &mut |delta| {
                deltas.push(delta.to_owned());
                Ok(())
            },
        );

        worker.join().unwrap();
        assert_eq!(result.unwrap().done_reason.as_deref(), Some("stop"));
        assert_eq!(deltas, vec!["resposta"]);
    }

    #[test]
    fn missing_terminal_event_preserves_partial_delta_and_returns_incomplete() {
        let body = concat!(
            r#"{"model":"qwen3.5:2b","message":{"role":"assistant","content":"parcial"},"done":false}"#,
            "\n",
        );
        let (endpoint, worker) = fake_ollama(MODEL_HASH, content_length_response(200, body));
        let profile = ready_profile(endpoint);
        let cancellation = ConversationCancellation::new();
        let mut deltas = Vec::new();

        let result = OllamaChatGenerationAdapter::new().generate_stream(
            &profile,
            &fixture_context(),
            &cancellation,
            &mut |delta| {
                deltas.push(delta.to_owned());
                Ok(())
            },
        );

        worker.join().unwrap();
        assert!(matches!(
            result,
            Err(ChatGenerationFailure::IncompleteStream)
        ));
        assert_eq!(deltas, vec!["parcial"]);
    }

    #[test]
    fn provider_error_after_partial_delta_is_not_promoted_to_success() {
        let body = concat!(
            r#"{"model":"qwen3.5:2b","message":{"role":"assistant","content":"parcial"},"done":false}"#,
            "\n",
            r#"{"error":"private provider diagnostic"}"#,
            "\n",
        );
        let (endpoint, worker) = fake_ollama(MODEL_HASH, content_length_response(200, body));
        let profile = ready_profile(endpoint);
        let cancellation = ConversationCancellation::new();
        let mut deltas = Vec::new();

        let result = OllamaChatGenerationAdapter::new().generate_stream(
            &profile,
            &fixture_context(),
            &cancellation,
            &mut |delta| {
                deltas.push(delta.to_owned());
                Ok(())
            },
        );

        worker.join().unwrap();
        match result {
            Err(ChatGenerationFailure::Provider(failure)) => {
                assert_eq!(failure.kind(), ProviderFailureKind::Provider);
                assert!(
                    !failure
                        .actionable_message()
                        .contains("private provider diagnostic")
                );
            }
            other => panic!("expected a provider failure, received {other:?}"),
        }
        assert_eq!(deltas, vec!["parcial"]);
    }

    #[test]
    fn callback_cancellation_stops_before_terminal_event() {
        let body = success_events();
        let (endpoint, worker) = fake_ollama(MODEL_HASH, content_length_response(200, body));
        let profile = ready_profile(endpoint);
        let context = fixture_context();
        let cancellation = ConversationCancellation::new();
        let callback_cancellation = cancellation.clone();
        let mut deltas = Vec::new();

        let result = OllamaChatGenerationAdapter::new().generate_stream(
            &profile,
            &context,
            &cancellation,
            &mut |delta| {
                deltas.push(delta.to_owned());
                callback_cancellation.request();
                Ok(())
            },
        );

        worker.join().unwrap();
        assert!(matches!(result, Err(ChatGenerationFailure::Cancelled)));
        assert!(cancellation.is_requested());
        assert_eq!(deltas, vec!["Olá "]);
    }

    #[test]
    fn digest_mismatch_aborts_before_posting_conversation_content() {
        let (endpoint, worker) =
            fake_identity_only("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb");
        let profile = ready_profile(endpoint);
        let cancellation = ConversationCancellation::new();
        let mut received = Vec::new();

        let result = OllamaChatGenerationAdapter::new().generate_stream(
            &profile,
            &fixture_context(),
            &cancellation,
            &mut |delta| {
                received.push(delta.to_owned());
                Ok(())
            },
        );

        let requests = worker.join().unwrap();
        match result {
            Err(ChatGenerationFailure::Provider(failure)) => {
                assert_eq!(failure.kind(), ProviderFailureKind::Validation);
            }
            other => panic!("expected digest validation failure, received {other:?}"),
        }
        assert_eq!(requests.len(), 1);
        assert!(requests[0].0.starts_with("GET /api/tags "));
        assert!(received.is_empty());
    }

    #[test]
    fn pre_cancelled_generation_does_not_open_a_network_connection() {
        let (endpoint, listener) = loopback_endpoint();
        let profile = ready_profile(endpoint);
        let cancellation = ConversationCancellation::new();
        assert!(cancellation.request());

        let result = OllamaChatGenerationAdapter::new().generate_stream(
            &profile,
            &fixture_context(),
            &cancellation,
            &mut |_| Ok(()),
        );

        assert!(matches!(result, Err(ChatGenerationFailure::Cancelled)));
        listener.set_nonblocking(true).unwrap();
        assert!(listener.accept().is_err());
    }

    #[test]
    fn http_provider_error_is_classified_without_forwarding_response_body() {
        let (endpoint, worker) = fake_ollama(
            MODEL_HASH,
            content_length_response(503, r#"{"error":"private server detail"}"#),
        );
        let profile = ready_profile(endpoint);
        let cancellation = ConversationCancellation::new();

        let result = OllamaChatGenerationAdapter::new().generate_stream(
            &profile,
            &fixture_context(),
            &cancellation,
            &mut |_| Ok(()),
        );

        worker.join().unwrap();
        match result {
            Err(ChatGenerationFailure::Provider(failure)) => {
                assert_eq!(failure.kind(), ProviderFailureKind::Provider);
                assert!(
                    !failure
                        .actionable_message()
                        .contains("private server detail")
                );
            }
            other => panic!("expected an HTTP provider failure, received {other:?}"),
        }
    }
    #[test]
    fn real_ollama_runtime_streams_a_response_when_configured() {
        let Ok(endpoint_text) = std::env::var("CAPRI_OLLAMA_REAL_ENDPOINT") else {
            return;
        };
        let Ok(model_id) = std::env::var("CAPRI_OLLAMA_REAL_MODEL") else {
            return;
        };

        let endpoint = ProviderEndpoint::parse(endpoint_text).unwrap();
        let discovery = OllamaLocalProviderAdapter::new();
        let models = discovery
            .discover_models(&endpoint, Duration::from_secs(240))
            .expect("real Ollama model discovery should succeed");
        let descriptor = models
            .iter()
            .find(|model| model.key().model_id().as_str() == model_id)
            .expect("the requested real Ollama model must be installed");
        let digest = descriptor
            .model_digest()
            .expect("Ollama discovery must supply a model digest")
            .to_owned();

        let mut profile = ProviderProfile::new_awaiting_connection_test(
            ProfileId::new("profile-real-ollama").unwrap(),
            "Real Ollama CI profile",
            descriptor.key().clone(),
            endpoint,
            None,
            300,
        )
        .unwrap()
        .with_model_digest(Some(digest))
        .unwrap();
        profile.mark_ready_after_verified_connection().unwrap();

        let context = fixture_context();
        let cancellation = ConversationCancellation::new();
        let mut response = String::new();
        let mut on_delta = |delta: &str| {
            response.push_str(delta);
            Ok(())
        };
        let metadata = OllamaChatGenerationAdapter::new()
            .generate_stream(&profile, &context, &cancellation, &mut on_delta)
            .expect("real Ollama /api/chat stream should finish successfully");
        drop(on_delta);

        assert_eq!(metadata.model, model_id);
        assert!(
            !response.trim().is_empty(),
            "real Ollama must return non-empty assistant content"
        );
    }

}
