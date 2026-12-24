//! # LibraryStore::Interface::Dialect::Digest_For

use super::*;

/// SHA-256 over the descriptor's canonical text form.
pub fn Fn(Each:&Type) -> String { To_Dialect::Fn(Each).Digest() }
