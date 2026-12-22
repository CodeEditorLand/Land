//! # Composite::Seal: deterministic sealing, digests and canonical text
//!
//! ## Contract
//!
//! - `Digest_Of(<Text>) -> <Digest>`: SHA-256 of UTF-8 text as 64 lowercase hex
//!   chars; `Canonical(<Text>)`: tabs, newlines and carriage returns become
//!   spaces; `Verify(<Text>, <Digest>) -> bool`: true iff `Digest_Of(<Text>) ==
//!   <Digest>`.
//!
//! ## Limits
//!
//! - Delegates to `Kernel::Identity`; no second hash implementation.

/// A stable lowercase hex digest.
pub type Digest = Kernel::Identity::Digest;

/// SHA-256 of UTF-8 text as lowercase hex.
pub fn Digest_Of(Text:&str) -> Digest { Kernel::Identity::Digest_Of(Text) }

/// Fold text into one canonical line: tabs, newlines and carriage returns
/// become spaces.
pub fn Canonical(Value:&str) -> String { Kernel::Identity::Canonical(Value) }

/// Whether a digest matches the SHA-256 of the given text.
pub fn Verify(Text:&str, Digest:&str) -> bool {

	Kernel::Identity::Verify(Text, Digest)
}
