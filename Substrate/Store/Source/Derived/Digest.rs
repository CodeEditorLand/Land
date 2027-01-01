//! # LibraryStore::Derived::Digest: the derived-row digest algorithm tag
//!
//! ## Contract
//!
//! - `Algorithm` MUST be the tag written as `DigestAlgorithm` in derived
//!   metadata; a reader MUST accept a metadata row without the tag (legacy) and
//!   MUST refuse an unknown tag.
//! - The canonical row digest and its incremental builder are owned by
//!   `Hosted::Digest::Rows::{Fn, Builder}`: the one row-digest implementation
//!   shared by family tables, derived kinds and Kernel row digests.
//!
//! ## Limits
//!
//! - Pure algorithm tag; digest computation and metadata writing live in
//!   `Hosted::Digest::Rows`, `Derived::Publish` and `Derived::Read`.

/// The digest algorithm tag written to derived metadata.
pub const Algorithm: &str = "Land.Derived.Digest/1";
