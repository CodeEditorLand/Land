//! # Hosted::ExtensionCompatibility::VSIX: VSIX manifest fields, facts and built-in pin constraints
//!
//! ## Contract
//!
//! - `Is_Safe_Field::Fn(&str) -> bool` and `Validate_Field::Fn(&'static str,
//!   &str) -> Result<(), Refusal>`: one manifest field safe to become part of
//!   an install path (non-empty, unpadded, not a dot segment, no
//!   control/reserved characters, at most 200 bytes, not ending with a dot).
//! - `Is_Safe_Pin_Segment::Fn(&str) -> bool`: one safe product-pin segment
//!   (non-empty ASCII letters, digits, `.`, `-` or `_`, not `.` or `..`).
//! - `ManifestFacts::Struct`: one manifest's VSIX identity fields (`Publisher`,
//!   `Name`, `Version`).
//! - `Manifest_Facts::Fn(&Value) -> Result<ManifestFacts, Refusal>`: reads and
//!   validates `publisher`, `name` and `version`.
//! - `Pin_Matches_Manifest::Fn(Name, Version, &Manifest) -> Compatibility`:
//!   whether a built-in pin (`Name@Version`) matches the parsed staged
//!   manifest.
//!
//! ## Limits
//!
//! - Pure value validation; archive reads and install paths stay with the
//!   installer.

pub mod Is_Safe_Field;

pub mod Is_Safe_Pin_Segment;

pub mod ManifestFacts;

pub mod Manifest_Facts;

pub mod Pin_Matches_Manifest;

pub mod Validate_Field;
