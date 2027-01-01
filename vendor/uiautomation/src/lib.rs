//! Restricted read-only UI Automation subset vendored for Capri.

pub mod core;
pub mod errors;
pub mod filters;
pub(crate) mod logs;
pub mod types;
pub mod variants;

pub use self::errors::{Error, Result};
pub use self::core::{UIAutomation, UIElement, UITreeWalker, UIMatcher};
