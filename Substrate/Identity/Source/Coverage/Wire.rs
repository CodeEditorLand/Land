//! # Identity::Coverage::Wire: the published v1 domain object
//!
//! ## Contract
//!
//! - `CoverageWire`: the published v1 domain object, read back, with `Digest`
//!   and `Coverage` keys.
//!
//! ## Limits
//!
//! - Private to `Coverage`; a plain deserialisation shape.

/// The published v1 domain object, read back.
#[derive(Deserialize)]
pub(super) struct CoverageWire {
	/// The digest text, empty for the variants that have none.
	pub(super) Digest: String,

	/// The coverage word.
	pub(super) Coverage: String,
}

use serde::Deserialize;
