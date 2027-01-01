//! # Kernel::Refusal::Kind: the class of a refusal
//!
//! ## Contract
//!
//! - `RefusalKindEnum`: `Missing`, `Invalid`, `Conflict` or `Unsupported`.
//!
//! ## Limits
//!
//! - A copyable label only; `Name::Fn` renders the lowercase word.

pub mod Name;

/// The class of a refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalKindEnum {

	Missing,

	Invalid,

	Conflict,

	Unsupported,
}
