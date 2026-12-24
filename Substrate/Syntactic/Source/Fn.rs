//! # Syntactic::Fn: Fn

/// Parse one file, choosing the backend by extension.
pub fn Fn(Path:&Path) -> Result<Summary::Type::Struct, Fault> {
	S!(Guard(Path.is_file(), Fault::Missing(Path.display().to_string())));

	let Text = S!(
		std::fs::read_to_string(Path) |> Context(Path.display())
	)
	.map_err(Fault::Read)?;

	let Extension = S!(
		Path.extension()
			|> Map(|Each| Each.to_string_lossy().to_lowercase())
			|> Default
	);

	match Extension.as_str() {
		"rs" => Rust::Fn::Fn(&Text),

		"ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs" => {
			TypeScript::Read::Fn::Fn(&Text)
		},

		Other => Err(Fault::Unknown(Other.to_string())),
	}
}

use std::{fmt, path::Path};

use crate::Fault::Enum as Fault;
use crate::Rust as Rust;
use crate::Summary as Summary;
use crate::TypeScript as TypeScript;
