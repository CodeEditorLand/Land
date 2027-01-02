//! # Projective::File: write a projection and gate its committed bytes
//!
//! ## Contract
//!
//! - `Write::Fn(<Dir>, <File>, <Text>)` MUST write `<Dir>/Model/<File>` through
//!   `Hosted::File::Writes::WriteChanged::Fn` and MUST refuse an empty file name.
//! - `Gate::Fn(<Dir>, <File>, <Expected>)` MUST refuse a missing or stale
//!   projection and MUST name both digests.
//! - `Digest_Of::Fn(<Text>)` MUST delegate to
//!   `Compositional::Graph::Fold::Digest_Of::Fn`; `Hex::Fn(<Bytes>)` MUST
//!   return lowercase hex.
//!
//! ## Limits
//!
//! - File writing and gating only; rendering and domain projections stay in
//!   their owners.

pub mod Digest_Of;

pub mod Gate;

pub mod Hex;

pub mod Write;
