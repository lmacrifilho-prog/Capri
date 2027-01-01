//! Adaptadores concretos para os contratos de aplicação Capri.

#![forbid(unsafe_code)]

pub(crate) mod local_template_engine;
pub mod local_template_ocr;

pub mod builtin_tool_executor;
pub mod ollama_chat_generation_adapter;
pub mod ollama_local_provider_adapter;

#[cfg(windows)]
pub mod windows_secret_store;

#[cfg(windows)]
pub mod windows_uia_observation;

pub mod skill_package_directory_reader;

pub mod browser_navigation_policy;
pub mod browser_network_proxy;
pub mod mcp_streamable_http;

pub(crate) mod dns_resolution_gate;

#[cfg(windows)]
pub mod browser_webview;
pub mod sqlite_agent_run_store;
pub mod sqlite_conversation_repository;
pub mod sqlite_mcp_server_registry;
pub mod sqlite_mcp_tool_catalog;
pub mod sqlite_skill_catalog_store;
pub mod sqlite_task_audit_sink;
pub mod sqlite_task_checkpoint_store;
pub mod sqlite_tool_audit_sink;

pub mod sqlite_provider_profile_repository;

#[cfg(windows)]
pub mod windows_provider_profile_storage;
