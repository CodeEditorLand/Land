//! # Identity::BuildInfo::Render::Docs: render the build info as Markdown documentation
//!
//! ## Contract
//!
//! - `Fn(Info:&Struct) -> String`: one Markdown document with a table of every
//!   field and its value; pipe characters in values are escaped.
//! - Deterministic: the same record yields identical text.

/// Render the build info as Markdown documentation.
pub fn Fn(Info:&BuildInfoModelRow) -> String {
	let Features = if Info.Features.is_empty() {
		String::from("_(none)_")
	} else {
		Info.Features
			.iter()
			.map(|Each| format!("`{Each}`"))
			.collect::<Vec<String>>()
			.join(", ")
	};

	let mut Out = String::from(
		"# BuildInfo\n\nProjected from `Element/Sky/Public/product.json` and the resolved build environment by `Maintain Codegen Identity`. Do not edit by hand.\n\n",
	);

	for (Field, Value) in [
		("Schema", format!("`{}`", Info.Schema)),
		("Product", Info.Product.clone()),
		("Version", Info.Version.clone()),
		("Channel", Info.Channel.clone()),
		("Commit", Info.Commit.clone()),
		("Build date", Info.Build_Date.clone()),
		("Build kind", Info.Build_Kind.clone()),
		("Platform", Info.Platform.clone()),
		("Features", Features),
	] {
		Out.push_str(&format!("- **{Field}**: {Value}\n"));
	}

	Out
}

use super::super::Model::BuildInfoModelRow;
