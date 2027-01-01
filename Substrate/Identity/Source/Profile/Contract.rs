//! # Identity::Profile::Contract: digest a foreign domain tree
//!
//! ## Contract
//!
//! - `Enum::Contract(&self, <Domain>, <Value>) ->
//!   Error::Result::ErrorResultType<Digest::IdentityDigest>`: seals a recorded
//!   foreign domain and a JSON tree.
//!
//! ## Limits
//!
//! - Deliberately not the path `Fingerprint` and `Seal` take, so an arbitrary
//!   `Serialize` still cannot reach a build key.

impl IdentityProfile {
	/// The digest of a recorded foreign domain and a JSON tree.
	///
	/// This is the entry point the recorded sorted vectors are replayed
	/// through: their contract is defined over JSON, so the value is a tree
	/// rather than one of this context's sealed types. It is deliberately not
	/// the path `Fingerprint` and `Seal` take, so an arbitrary `Serialize`
	/// still cannot reach a build key.
	///
	/// # Errors
	///
	/// Returns the error from `Canonical` when the tree cannot be encoded.
	pub fn Contract(
		&self,

		Domain: &str,

		Value: &serde_json::Value,
	) -> super::super::Error::Result::ErrorResultType<
		super::super::Digest::IdentityDigest,
	> {
		let Canonical = self.Canonical(Value)?;

		Ok(super::super::Seal::Bytes::Fn(*self, Domain.as_bytes(), &Canonical))
	}
}

use super::IdentityProfile;
