//! # Kernel::Identity::DigestParts: digest joined parts
//!
//! ## Contract
//!
//! - `Fn(<Parts>) -> Digest::IdentityDigest`: joins the parts with `|` and hashes them:
//!   the family digest convention.
//!
//! ## Limits
//!
//! - Delegates to `DigestOf::Fn` on the joined text.

/// Join the parts with `|` and hash them: the family digest convention.
pub fn Fn(Parts:&[&str]) -> super::Digest::IdentityDigest {

	super::DigestOf::Fn(&Parts.join("|"))
}
