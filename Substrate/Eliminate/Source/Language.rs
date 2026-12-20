//! # Eliminate::Language: which inliner handles one path
//!
//! ## Contract
//!
//! - `Enum`: the closed set of source kinds: `Rust`, `TS`, `TSX`, `JS` and
//!   `JSX`.
//! - `Of(Path:&Path) -> Option<Enum>`: map a file path's extension to its kind:
//!   `.rs` is `Rust`; `.ts`, `.mts` and `.cts` are `TS`; `.tsx` is `TSX`;
//!   `.js`, `.mjs` and `.cjs` are `JS`; `.jsx` is `JSX`; anything else is
//!   `None`.
//! - `MUST` be the one extension table the crate and its callers read
//!   (mechanism: `Source`, `TypeScript::LanguageOf`, `Maintain`'s
//!   `Process::File`).
//!
//! ## Limits
//!
//! - Does not read the file or check its contents.
//! - Does not classify non-script assets (JSON, Markdown, TOML).
//!
//! Because: every consumer that asks "is this Rust or a script" must agree on
//! the extension set, so the table lives in one file.

use std::path::Path;

/// The source kinds the inliner understands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {

	/// Rust source.
	Rust,

	/// TypeScript source.
	TS,

	/// TypeScript JSX source.
	TSX,

	/// JavaScript source.
	JS,

	/// JavaScript JSX source.
	JSX,
}

/// The source kind a path's extension names, or `None` for an asset.
pub fn Of(Path:&Path) -> Option<Enum> {

	let Extension =
		Path.extension().and_then(|Each| Each.to_str()).unwrap_or("");

	match Extension {
		"rs" => Some(Enum::Rust),

		"ts" | "mts" | "cts" => Some(Enum::TS),

		"tsx" => Some(Enum::TSX),

		"js" | "mjs" | "cjs" => Some(Enum::JS),

		"jsx" => Some(Enum::JSX),

		_ => None,
	}
}
