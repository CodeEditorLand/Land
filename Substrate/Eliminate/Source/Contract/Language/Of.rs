//! # Eliminate::Contract::Language::Of: the extension table

/// The source kind a path's extension names, or `None` for an asset.
pub fn Fn(Path:&Path) -> Option<Enum> {

	match Path.extension().and_then(|Each| Each.to_str()).unwrap_or("") {
		"rs" => Some(Enum::Rust),

		"ts" | "mts" | "cts" => Some(Enum::TS),

		"tsx" => Some(Enum::TSX),

		"js" | "mjs" | "cjs" => Some(Enum::JS),

		"jsx" => Some(Enum::JSX),

		_ => None,
	}
}

use std::path::Path;

use super::Enum;
