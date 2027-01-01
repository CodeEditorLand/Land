//! # Reactor::Supervisor::ChildID: a supervisor-local child identity
//!
//! ## Contract
//!
//! - `get() -> u64` MUST return the monotonic supervisor-local identifier.
//! - `Display` MUST render the bare numeric identifier.
//! - Two ids from the same supervisor MUST be equal only when they name the
//!   same child.
//!
//! ## Limits
//!
//! - IDs are assigned per supervisor and are not globally unique across
//!   supervisors; they are never reused until `u64` saturation.

/// A supervisor-local identity for one child task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ChildID(u64);

impl ChildID {
	/// Build a child id from its raw counter value.
	pub(super) const fn new(value: u64) -> Self { Self(value) }

	/// Return the raw supervisor-local identifier.
	pub const fn get(&self) -> u64 { self.0 }
}

impl std::fmt::Display for ChildID {
	fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(formatter, "{}", self.0)
	}
}
