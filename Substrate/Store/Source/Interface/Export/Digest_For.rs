//! # LibraryStore::Interface::Export::Digest_For: SHA-256 over the declaration's canonical text form

/// SHA-256 over the declaration's canonical text form.
pub fn Fn(Each: &Type) -> String { To_Export::Fn(Each).Digest() }

use super::*;
