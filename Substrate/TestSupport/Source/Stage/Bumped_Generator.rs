//! # TestSupport::Stage::Bumped_Generator: identity with a changed generator
//!
//! ## Contract
//!
//! - `Fn(<Identity>) -> Identity`: clones the identity and suffixes `Generator`
//!   with `+next`.
//!
//! ## Limits
//!
//! - Pure; other identity fields stay unchanged.

/// Clone the identity with a changed generator identity.
pub fn Fn(Identity: &Identity) -> Identity {
	let mut Bumped = Identity.clone();

	Bumped.Generator.push_str("+next");

	Bumped
}

use Hosted::Stage::Cache::Identity;
