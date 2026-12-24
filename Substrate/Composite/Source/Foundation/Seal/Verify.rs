//! # Composite::Foundation::Seal::Verify: Verify

use crate::Foundation::Seal::Digest::Type as Digest;
use crate::Foundation::Seal::Verify::Fn as Verify;

/// Whether a digest matches the SHA-256 of the given text.
pub fn Fn(Text:&str, Digest:&str) -> bool {
	Kernel::Identity::Verify::Fn(Text, Digest)
}
