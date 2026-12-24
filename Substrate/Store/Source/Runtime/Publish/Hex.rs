//! # LibraryStore::Runtime::Publish::Hex

use super::*;

/// Lowercase hex, so the digest is comparable as text.
pub(super) fn Fn(Bytes:&[u8]) -> String { Kernel::Identity::Hex::Fn(Bytes) }
