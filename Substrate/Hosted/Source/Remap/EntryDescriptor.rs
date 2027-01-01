//! # Hosted::Remap::EntryDescriptor: a key and value projection
//!
//! ## Contract
//!
//! - `Project_Entry` consumes one source value and returns its destination key
//!   plus output value, or a typed `ProjectError`.
//! - `Is_Affine` is conservative and truthful for the key part.
//! - Value-dependent descriptors (`WidenBy`) use this trait; key-only
//!   descriptors lift through `LiftKeyMap`.
//!
//! ## Limits
//!
//! - No injectivity claim; entry streams are verified by `Scanned` or handled
//!   by an explicit `CollisionPolicy`.

/// A pure key-and-value projection.
pub trait EntryDescriptor {
	/// The source key type.
	type SourceKey: Key;

	/// The source value type.
	type SourceValue;

	/// The destination key type.
	type DestinationKey: Key;

	/// The output value type.
	type OutputValue;

	/// Projects one key and value into a destination key and output value.
	fn Project_Entry(
		&self,

		Key: &Self::SourceKey,

		Value: Self::SourceValue,
	) -> Result<(Self::DestinationKey, Self::OutputValue), ProjectError>;

	/// Whether the key projection is affine.
	fn Is_Affine(&self) -> bool { false }
}

use super::{Key::Key, ProjectError::ProjectError};
