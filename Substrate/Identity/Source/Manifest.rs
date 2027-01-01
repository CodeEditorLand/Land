//! # Identity::Manifest: the package name and version from `Cargo.toml`
//!
//! ## Contract
//!
//! - `Fn(Package) -> Option<(String, String)>`: read `<Package>/Cargo.toml` and
//!   return `[package].name` and `[package].version`.
//! - `MUST` return `None` when the manifest is missing, unreadable, does not
//!   parse, or states no name or version (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Reads only `[package].name` and `[package].version`; workspace inheritance
//!   and other tables are ignored.
//! - Does not watch the manifest; the build script's inventory does that.

/// The package name and version from `<Package>/Cargo.toml`.
pub fn Fn(Package: &Path) -> Option<(String, String)> {

	let Text = std::fs::read_to_string(Package.join("Cargo.toml")).ok()?;

	let Value: toml::Value = toml::from_str(&Text).ok()?;

	let Package = Value.get("package")?;

	Some((
		Package.get("name")?.as_str()?.to_string(),

		Package.get("version")?.as_str()?.to_string(),
	))
}

use std::path::Path;
