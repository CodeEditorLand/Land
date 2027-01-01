//! # Operational::Activation::Receipt::Digest: the receipt's digest
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> Kernel::Identity::Digest::Type` MUST return the stable
//!   digest of the invocation text, outcome and evidence.
//!
//! ## Limits
//!
//! - Delegates to `Kernel::Identity::DigestOf::Fn`.

/// Stable digest of the invocation text, outcome and evidence.
pub fn Fn(Receipt:&super::Struct) -> Kernel::Identity::Digest::IdentityDigest {

	Kernel::Identity::DigestOf::Fn(&super::Text::Fn(Receipt))
}
