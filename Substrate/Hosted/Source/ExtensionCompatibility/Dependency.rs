//! # Hosted::ExtensionCompatibility::Dependency: extension identifiers and dependency parsing
//!
//! ## Contract
//!
//! - `Same_Extension_ID::Fn(&str, &str) -> bool`: case-insensitive identifier
//!   comparison matching VS Code's `areSameExtensions`.
//! - `Is_Valid_Extension_ID::Fn(&str) -> bool`: `publisher.name` shape.
//! - `Declared_Dependencies_Of::Fn(&Value)` and `Declared_Pack_Of::Fn(&Value)`:
//!   dependency / pack strings declared by a raw manifest value in declaration
//!   order (non-string entries skipped).
//! - `Declared_Dependencies::Fn(&Manifest)` and `Declared_Pack::Fn(&Manifest)`:
//!   the dependency / pack strings of a parsed manifest.
//! - `Missing_Dependencies::Fn(&Manifest, &Installed) -> Vec<String>`: declared
//!   dependencies absent from `Installed` (case-insensitive), preserving
//!   declaration order.
//! - `Evaluate_Dependencies::Fn(&Manifest, &Installed) -> Compatibility`: one
//!   typed refusal per missing or malformed dependency.
//!
//! ## Limits
//!
//! - Pure value comparison; resolution and install stay with the callers.

pub mod Declared_Dependencies;

pub mod Declared_Dependencies_Of;

pub mod Declared_Pack;

pub mod Declared_Pack_Of;

pub mod Evaluate_Dependencies;

pub mod Is_Valid_Extension_ID;

pub mod Missing_Dependencies;

pub mod Same_Extension_ID;
