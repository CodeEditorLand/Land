//! # Operational::Activation::Receipt::Digest: the receipt's digest
//!
//! ## Contract
//!
//! - `Digest(&self) -> Kernel::Identity::Digest::Type` MUST return the stable
//!   digest of the cue name, attempt, outcome and evidence.
//!
//! ## Limits
//!
//! - Delegates to `Kernel::Identity::DigestOf::Fn`.

impl super::Struct {

	/// Stable digest of the cue name, attempt, outcome and evidence.
	pub fn Digest(&self) -> Kernel::Identity::Digest::Type {
		Kernel::Identity::DigestOf::Fn(&self.Text())
	}
}
