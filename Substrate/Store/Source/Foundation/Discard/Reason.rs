//! # LibraryStore::Foundation::Discard::Reason: why a handler intentionally answers null
//!
//! ## Limits
//!
//! - Static metadata; the reason is carried by the call site.

/// Why an IPC handler intentionally answers `null`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Struct(&'static str);

pub mod New;

pub mod As_Str;
