//! # LibraryStore::Runtime::Publish::Hex: lowercase hex, so the digest is comparable as text

/// Lowercase hex, so the digest is comparable as text.
pub(super) fn Fn(Bytes: &[u8]) -> String { Kernel::Identity::Hex::Fn(Bytes) }

use super::*;
