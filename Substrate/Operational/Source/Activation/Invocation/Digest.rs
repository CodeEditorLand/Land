//! # Operational::Activation::Invocation::Digest: the invocation's digest
//!
//! ## Contract
//!
//! - `Digest(&self) -> Kernel::Identity::Digest::Type` MUST return the
//!   invocation's stable digest over its text form.
//!
//! ## Limits
//!
//! - Delegates to `Kernel::Identity::DigestOf::Fn`.

impl super::ActivationInvocation {
	/// The invocation's stable digest over its text form.
	pub fn Digest(&self) -> Kernel::Identity::Digest::IdentityDigest {
		Kernel::Identity::DigestOf::Fn(&self.Text())
	}
}
