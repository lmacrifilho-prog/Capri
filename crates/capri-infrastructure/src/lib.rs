//! Adaptadores concretos para os contratos de aplicação Capri.

#![forbid(unsafe_code)]

pub mod builtin_tool_executor;
pub mod ollama_chat_generation_adapter;
pub mod ollama_local_provider_adapter;

#[cfg(windows)]
pub mod windows_secret_store;

pub mod skill_package_directory_reader;

pub mod sqlite_agent_run_store;
pub mod sqlite_conversation_repository;
pub mod sqlite_skill_catalog_store;
pub mod sqlite_task_audit_sink;
pub mod sqlite_task_checkpoint_store;
pub mod sqlite_tool_audit_sink;

pub mod sqlite_provider_profile_repository;

#[cfg(windows)]
pub mod windows_provider_profile_storage;

#[cfg(windows)]
mod windows_uia_readonly;

#[cfg(windows)]
pub mod windows_computer_use;
