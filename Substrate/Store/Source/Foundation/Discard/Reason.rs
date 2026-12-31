//! # LibraryStore::Foundation::Discard::Reason: why a handler intentionally answers null
//!
//! ## Limits
//!
//! - Static metadata; the reason is carried by the call site.

/// Why an IPC handler intentionally answers `null`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DiscardReasonRow(&'static str);

#[path = "Reason/New.rs"]
pub mod New;

#[path = "Reason/As_Str.rs"]
pub mod As_Str;
