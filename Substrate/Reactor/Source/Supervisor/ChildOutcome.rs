//! # Reactor::Supervisor::ChildOutcome: how one supervised child ended
//!
//! ## Contract
//!
//! - `Completed(T)` MUST carry the value returned by a normally finished child.
//! - `Panicked` MUST mean the child task unwound and was not (or could no
//!   longer be) restarted; the panic payload is dropped.
//! - `Cancelled` MUST mean the child was aborted or otherwise cancelled; it is
//!   never restarted.
//! - `is_completed`, `is_panicked` and `is_cancelled` MUST report the matching
//!   variant.
//!
//! ## Limits
//!
//! - A value vocabulary only; it does not decide restarts by itself.

/// How one supervised child task ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChildOutcome<T> {

	/// The child returned its value normally.
	Completed(T),

	/// The child panicked and was not restarted again.
	Panicked,

	/// The child was aborted or cancelled.
	Cancelled,
}

impl<T> ChildOutcome<T> {

	/// Whether the child returned a value.
	pub fn is_completed(&self) -> bool { matches!(self, Self::Completed(_)) }

	/// Whether the child ended by panicking.
	pub fn is_panicked(&self) -> bool { matches!(self, Self::Panicked) }

	/// Whether the child was cancelled or aborted.
	pub fn is_cancelled(&self) -> bool { matches!(self, Self::Cancelled) }
}
