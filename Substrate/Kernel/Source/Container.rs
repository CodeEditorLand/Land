//! # Kernel::Container: an optional owned value
//!
//! ## Contract
//!
//! - `Enum<T>` is either `Empty` or `Full(T)`.
//! - `Empty()` / `Full(<Value>)` / `New::Fn(<Option>)` MUST build the matching
//!   state.
//! - `IsEmpty::Fn()` MUST be true iff the container holds no value.
//! - `Get::Fn()` MUST return `Some(&Value)` when full, else `None`.
//! - `Take::Fn()` MUST consume the container and return its value when full.
//! - `Map::Fn(<Change>)` MUST apply `Change` to a full value and keep `Empty`
//!   empty.
//!
//! ## Limits
//!
//! - At most one value; a counted group is `Group<T>`.
//! - No shared access, interior mutability, allocation or I/O.
//!
//! Schema index: this file holds `Container::Enum` and declares its children.

pub mod Get;

pub mod IsEmpty;

pub mod Map;

pub mod New;

pub mod Take;

/// A container holding zero or one owned value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enum<T> {

	Empty(),

	Full(T),
}
