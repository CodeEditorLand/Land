//! # Hosted::Remap::Parallel::DenseKey: a destination key with a dense index
//!
//! ## Contract
//!
//! - `Index` converts a destination key into `0..Length` or returns
//!   `ProjectError::OutOfBounds`.
//! - `usize`, `u32` and `u64` keys are accepted; the integer conversion is
//!   checked before the length bound.
//!
//! ## Limits
//!
//! - Only dense scalar keys; sparse keys use `ScatterSparse`.

/// A destination key addressable in a dense destination.
pub trait DenseKey: Key {

	/// Converts the key into an index below `Length`.
	fn Index(&self, Length:usize) -> Result<usize, ProjectError>;
}

impl DenseKey for usize {

	fn Index(&self, Length:usize) -> Result<usize, ProjectError> {
		if *self < Length { Ok(*self) } else { Err(ProjectError::OutOfBounds) }
	}
}

impl DenseKey for u32 {

	fn Index(&self, Length:usize) -> Result<usize, ProjectError> {
		let Index =
			usize::try_from(*self).map_err(|_| ProjectError::OutOfBounds)?;

		if Index < Length { Ok(Index) } else { Err(ProjectError::OutOfBounds) }
	}
}

impl DenseKey for u64 {

	fn Index(&self, Length:usize) -> Result<usize, ProjectError> {
		let Index =
			usize::try_from(*self).map_err(|_| ProjectError::OutOfBounds)?;

		if Index < Length { Ok(Index) } else { Err(ProjectError::OutOfBounds) }
	}
}

use super::super::{Key::Key, ProjectError::ProjectError};
