//! # Factory::Report::Manifest::New: empty manifest
//!
//! ## Contract
//!
//! - `Struct::New() -> Struct`: builds an empty manifest.
//!
//! ## Limits
//!
//! - Empty only.

use super::Struct;

impl Struct {
	/// Build an empty manifest.
	pub fn New() -> Self { Self::default() }
}
