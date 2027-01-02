//! # Hosted::ExtensionCompatibility::Version: semantic version parsing, ordering and validity
//!
//! ## Contract
//!
//! - `Parse_Version_Core::Fn(&str) -> Option<(u64, u64, u64)>`: parse the
//!   numeric `major.minor.patch` core of one version string.
//! - `Compare_Version::Fn(&str, &str) -> Ordering`: semver ordering for
//!   registry versions (prerelease below the matching release, numeric
//!   segments numerically, non-numeric lexically), with the private
//!   `Compare_Core` and `Compare_Pre` helpers.
//! - `Is_PreRelease::Fn(&str) -> bool`: whether a version carries a semver
//!   pre-release suffix (`+build` does not count).
//! - `Is_Valid_Semantic_Version::Fn(&str) -> bool` with the private
//!   `Is_Semver_Identifier` helper: syntactically valid three-component
//!   semantic versions with optional prerelease/build metadata.
//!
//! ## Limits
//!
//! - Pure value parsing and ordering; no range evaluation lives here.

pub mod Compare_Core;

pub mod Compare_Pre;

pub mod Compare_Version;

pub mod Is_PreRelease;

pub mod Is_Semver_Identifier;

pub mod Is_Valid_Semantic_Version;

pub mod Parse_Version_Core;
