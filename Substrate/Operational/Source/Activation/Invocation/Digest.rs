//! # Operational::Activation::Invocation::Digest: the invocation's digest
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> Kernel::Identity::Digest::Type` MUST return the
//!   invocation's stable digest over its text form.
//!
//! ## Limits
//!
//! - Delegates to `Kernel::Identity::DigestOf::Fn`.

/// The invocation's stable digest over its text form.
pub fn Fn(
	Invocation: &super::Struct,
) -> Kernel::Identity::Digest::IdentityDigest {
	Kernel::Identity::DigestOf::Fn(&super::Text::Fn(Invocation))
}
