//! # Environment::Manifest::Manifest_Version: Manifest_Version

/// Read `[package].version` from a `Cargo.toml` text.
///
/// A manifest that inherits the field (`version.workspace = true`) resolves
/// it from the enclosing workspace root's `[workspace.package].version`,
/// walking up from the current directory (the crate root in a build script).
pub fn Fn(Manifest:&str) -> Result<String, String> {

	let Value:toml::Value = toml::from_str(Manifest)
		.map_err(|Why| format!("Cargo.toml does not parse: {Why}"))?;

	match Value.get("package").and_then(|Each| Each.get("version")) {
		Some(toml::Value::String(Version)) => Ok(Version.clone()),

		Some(toml::Value::Table(Table))

			if Table.get("workspace").and_then(|Each| Each.as_bool())

				== Some(true) =>
		{
			let Ok(Start) = std::env::current_dir() else {
				return Err(String::from(
					"Cargo.toml inherits package.version from a workspace, \
					 but the current directory is unreadable",
				));
			};

			let mut Cursor = Some(Start.as_path());

			while let Some(At) = Cursor {
				if let Ok(Text) =
					std::fs::read_to_string(&At.join("Cargo.toml"))

				{
					if let Ok(Root) = toml::from_str::<toml::Value>(&Text) {
						if let Some(Version) = Root
							.get("workspace")
							.and_then(|Each| Each.get("package"))
							.and_then(|Each| Each.get("version"))
							.and_then(|Each| Each.as_str())

						{
							return Ok(Version.to_string());
						}
					}
				}

				Cursor = At.parent();
			}

			Err(String::from(
				"Cargo.toml inherits package.version from a workspace that \
				 states none",
			))
		},

		_ => Err(String::from("Cargo.toml states no package.version")),
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use quote::quote;

use crate::Build::Build::BuildBuild as Build;
