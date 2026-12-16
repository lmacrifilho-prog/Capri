//! Adaptadores concretos para os contratos de aplicação Capri.

#![forbid(unsafe_code)]

#[cfg(windows)]
pub mod windows_secret_store;

pub mod sqlite_provider_profile_repository;
