//! # Factory::Report::Manifest::Digest: digest of the rendered manifest
//!
//! ## Contract
//!
//! - `Struct::Digest(&self) -> String`: stable digest of the rendered manifest.
//!
//! ## Limits
//!
//! - Delegates to `Report::DigestOf::Fn`.

use super::Struct;

impl Struct {
	/// Stable digest of the rendered manifest.
	pub fn Digest(&self) -> String {
		super::super::DigestOf::Fn(&self.Text())
	}
}
