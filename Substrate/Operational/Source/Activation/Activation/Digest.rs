//! # Operational::Activation::Activation::Digest: the activation's digest
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> Kernel::Identity::Digest::Type` MUST return the
//!   activation's stable digest over its text form.
//!
//! ## Limits
//!
//! - Delegates to `Kernel::Identity::DigestOf::Fn`.

/// The activation's stable digest over its text form.
pub fn Fn(
	Activation: &super::Struct,
) -> Kernel::Identity::Digest::IdentityDigest {
	Kernel::Identity::DigestOf::Fn(&super::Text::Fn(Activation))
}
