//! # Eliminate::Contract::Language::Of: the extension table

/// The source kind a path's extension names, or `None` for an asset.
pub fn Fn(Path: &Path) -> Option<ContractLanguage> {
	match Path.extension().and_then(|Each| Each.to_str()).unwrap_or("") {
		"rs" => Some(ContractLanguage::Rust),

		"ts" | "mts" | "cts" => Some(ContractLanguage::TS),

		"tsx" => Some(ContractLanguage::TSX),

		"js" | "mjs" | "cjs" => Some(ContractLanguage::JS),

		"jsx" => Some(ContractLanguage::JSX),

		_ => None,
	}
}

use std::path::Path;

use super::ContractLanguage;
