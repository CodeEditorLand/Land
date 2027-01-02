//! # Hosted::ExtensionManifest::Localization: package.nls flattening and %key% placeholder resolution
//!
//! ## Contract
//!
//! - `Messages::Fn(&Value) -> Map`: flattens `package.nls.json` into `key ->
//!   message`, accepting a string or a `{ "message": ... }` entry; any other
//!   entry shape is ignored.
//! - `ContainsPlaceholders::Fn(&Value) -> bool`: whether any string anywhere in
//!   the value is a `%placeholder%` key.
//! - `Resolve::Fn(&mut Value, &Map)`: replaces `%key%` string values anywhere
//!   in the manifest tree, leaving an unknown key or a non-string message
//!   unchanged.
//! - `ResolveCounted::Fn(&mut Value, &Map, &mut u32, &mut u32)`: the same
//!   replacement and counts the substitutions (`Replaced`) and unresolved keys
//!   (`Unresolved`).
//!
//! ## Limits
//!
//! - Pure value transformation; NLS file discovery and reading stay with the
//!   scanner that owns the runtime IO path.

pub mod ContainsPlaceholders;

pub mod Messages;

pub mod Resolve;

pub mod ResolveCounted;
