//! Restricted read-only UI Automation subset vendored for Capri.

#[macro_use]
#[rustfmt::skip]
pub(crate) mod logs;
#[rustfmt::skip]
pub mod core;
#[rustfmt::skip]
pub mod errors;
#[rustfmt::skip]
pub mod filters;
#[rustfmt::skip]
pub mod types;
#[rustfmt::skip]
pub mod variants;

pub use self::core::{UIAutomation, UIElement, UIMatcher, UITreeWalker};
pub use self::errors::{Error, Result};
