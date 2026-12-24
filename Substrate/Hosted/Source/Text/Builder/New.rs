//! # Hosted::Text::Builder::New: empty builder
//!
//! ## Contract
//!
//! - `Struct::New() -> Struct`: an empty builder.
//!
//! ## Limits
//!
//! - Empty only; no preloaded text.

use super::Struct;

impl Struct {
	/// An empty builder.
	pub fn New() -> Self { Self::default() }
}
