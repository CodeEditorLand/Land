//! # Composite::Foundation::Seal::Verify: Verify

/// Whether a digest matches the SHA-256 of the given text.
pub fn Fn(Text: &str, Digest: &str) -> bool {
	Kernel::Identity::Verify::Fn(Text, Digest)
}

use crate::Foundation::Seal::{
	Digest::SealDigest as Digest,
	Verify::Fn as Verify,
};
