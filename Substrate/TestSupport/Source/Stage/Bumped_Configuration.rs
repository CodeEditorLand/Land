//! # TestSupport::Stage::Bumped_Configuration: identity with a changed configuration
//!
//! ## Contract
//!
//! - `Fn(<Identity>) -> Identity`: clones the identity and suffixes
//!   `Configuration_Digest` with `+next`.
//!
//! ## Limits
//!
//! - Pure; other identity fields stay unchanged.

/// Clone the identity with a changed configuration digest.
pub fn Fn(Identity: &Identity) -> Identity {
	let mut Bumped = Identity.clone();

	Bumped.Configuration_Digest.push_str("+next");

	Bumped
}

use Hosted::Stage::Cache::Identity;
