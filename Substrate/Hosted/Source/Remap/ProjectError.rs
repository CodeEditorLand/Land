//! # Hosted::Remap::ProjectError: a descriptor could not project one key
//!
//! ## Contract
//!
//! - `ArithmeticOverflow` means checked key arithmetic left the destination
//!   domain.
//! - `OutOfBounds` means a coordinate, bit, or bounded source left its declared
//!   domain.
//! - `InvalidKey` means the key or descriptor construction violated a stated
//!   precondition.
//!
//! ## Limits
//!
//! - No key values are carried; the enclosing `RemapError` supplies the
//!   destination and collision context where it exists.

/// A projection failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProjectError {

	/// Checked arithmetic overflowed the destination domain.
	ArithmeticOverflow,

	/// A coordinate, bit, or bounded source left its domain.
	OutOfBounds,

	/// The key or descriptor construction was invalid.
	InvalidKey,
}

impl fmt::Display for ProjectError {

	fn fmt(&self, Formatter:&mut fmt::Formatter<'_>) -> fmt::Result {
		Formatter.write_str(match self {
			Self::ArithmeticOverflow => "remap projection overflowed",

			Self::OutOfBounds => "remap projection is out of bounds",

			Self::InvalidKey => "remap key or descriptor is invalid",
		})
	}
}

impl std::error::Error for ProjectError {}

use std::fmt;
