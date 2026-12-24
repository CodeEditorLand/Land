//! # Composite::Foundation::Seal::Digest_Of: Digest_Of

use crate::Foundation::Seal::Digest::Type as Digest;
use crate::Foundation::Seal::Digest_Of::Fn as Digest_Of;

/// SHA-256 of UTF-8 text as lowercase hex.
pub fn Fn(Text:&str) -> Digest { Kernel::Identity::DigestOf::Fn(Text) }
