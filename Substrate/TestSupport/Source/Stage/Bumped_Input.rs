//! # TestSupport::Stage::Bumped_Input: identity with a changed input
//!
//! ## Contract
//!
//! - `Fn(<Identity>) -> Identity`: clones the identity and suffixes
//!   `Input_Digest` with `+next`.
//!
//! ## Limits
//!
//! - Pure; other identity fields stay unchanged.

/// Clone the identity with a changed input digest.
pub fn Fn(Identity: &Identity) -> Identity {
	let mut Bumped = Identity.clone();

	Bumped.Input_Digest.push_str("+next");

	Bumped
}

use Hosted::Stage::Cache::Identity;
