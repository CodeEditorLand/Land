//! # Kernel::Container: an optional owned value
//!
//! ## Contract
//!
//! - `Container<T>` is either `Empty` or `Full(T)`.
//! - `Empty()` / `Full(<Value>)` / `New(<Option>)` MUST build the matching
//!   state.
//! - `Is_Empty()` MUST be true iff the container holds no value.
//! - `Get()` MUST return `Some(&Value)` when full, else `None`.
//! - `Take()` MUST consume the container and return its value when full.
//! - `Map(<Change>)` MUST apply `Change` to a full value and keep `Empty`
//!   empty.
//!
//! ## Limits
//!
//! - At most one value; a counted group is `Group<T>`.
//! - No shared access, interior mutability, allocation or I/O.

/// A container holding zero or one owned value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Container<T> {
	Empty,

	Full(T),
}

impl<T> Container<T> {
	/// The empty container.
	pub fn Empty() -> Self { Self::Empty }

	/// A container holding `Value`.
	pub fn Full(Value:T) -> Self { Self::Full(Value) }

	/// Build from an optional value.
	pub fn New(Value:Option<T>) -> Self {
		match Value {
			Some(Value) => Self::Full(Value),

			None => Self::Empty,
		}
	}

	/// Whether the container holds no value.
	pub fn Is_Empty(&self) -> bool { matches!(self, Self::Empty) }

	/// Borrow the held value.
	pub fn Get(&self) -> Option<&T> {
		match self {
			Self::Empty => None,

			Self::Full(Value) => Some(Value),
		}
	}

	/// Consume the container and return its value.
	pub fn Take(self) -> Option<T> {
		match self {
			Self::Empty => None,

			Self::Full(Value) => Some(Value),
		}
	}

	/// Map a full value; keep an empty container empty.
	pub fn Map<U>(self, Change:impl FnOnce(T) -> U) -> Container<U> {
		match self {
			Self::Empty => Container::Empty,

			Self::Full(Value) => Container::Full(Change(Value)),
		}
	}
}
