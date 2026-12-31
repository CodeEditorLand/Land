//! # Operational::Activation::Activation::Digest: the activation's digest
//!
//! ## Contract
//!
//! - `Digest(&self) -> Kernel::Identity::Digest::Type` MUST return the
//!   activation's stable digest over its text form.
//!
//! ## Limits
//!
//! - Delegates to `Kernel::Identity::DigestOf::Fn`.

impl super::ActivationActivation {
	/// The activation's stable digest over its text form.
	pub fn Digest(&self) -> Kernel::Identity::Digest::IdentityDigest {
		Kernel::Identity::DigestOf::Fn(&self.Text())
	}
}
