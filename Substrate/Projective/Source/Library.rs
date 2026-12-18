//! # Projective: committed projection files and their digest gate
//!
//! ## Contract
//!
//! - `Write(<Dir>, <File>, <Text>)` MUST write `<Dir>/Model/<File>` and MUST
//!   refuse an empty file name.
//! - `Gate(<Dir>, <File>, <Expected>)` MUST refuse a missing or stale
//!   projection and MUST name both digests.
//! - `Digest_Of(<Text>)` MUST delegate to `Connective::Digest_Of`;
//!   `Hex(<Bytes>)` MUST return lowercase hex.
//!
//! ## Limits
//!
//! - File writing and gating only; rendering and domain projections stay in
//!   their owners.
//! - No I/O beyond `<Dir>/Model/<File>`.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code
)]

#[macro_use]
pub mod Template;

pub mod File;

pub mod Render;
