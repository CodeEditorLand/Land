//! # Kernel::Optional: an optional owned value
//!
//! ## Contract
//!
//! - `Enum<T>` is either `Empty` or `Full(T)`.
//! - `Empty()` / `Full(<Value>)` / `New::Fn(<Option>)` MUST build the matching
//!   state.
//! - `IsEmpty::Fn()` MUST be true iff the optional holds no value.
//! - `Get::Fn()` MUST return `Some(&Value)` when full, else `None`.
//! - `Take::Fn()` MUST consume the optional and return its value when full.
//! - `Map::Fn(<Change>)` MUST apply `Change` to a full value and keep `Empty`
//!   empty.
//!
//! ## Limits
//!
//! - At most one value; a counted group is `Group<T>`.
//! - No shared access, interior mutability, allocation or I/O.
//! - `Optional` is the value-level absence primitive (the absence law L7
//!   `Option<Value>`); it is not the universal `Carrier::Container<Subject:
//!   Kind>` row.
//!
//! Schema index: this file holds `Optional::KernelOptional` and declares its
//! children.

pub mod Get;

pub mod IsEmpty;

pub mod Map;

pub mod New;

pub mod Take;

/// An optional holding zero or one owned value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KernelOptional<T> {
	Empty(),

	Full(T),
}
