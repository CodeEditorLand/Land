//! # Eliminate::Contract::Language: which inliner handles one path
//!
//! ## Contract
//!
//! - `ContractLanguage`: the closed set of source kinds: `Rust`, `TS`, `TSX`, `JS` and
//!   `JSX`.
//! - `Of::Fn(Path:&Path) -> Option<Enum>`: map a file path's extension to its
//!   kind: `.rs` is `Rust`; `.ts`, `.mts` and `.cts` are `TS`; `.tsx` is `TSX`;
//!   `.js`, `.mjs` and `.cjs` are `JS`; `.jsx` is `JSX`; anything else is
//!   `None`.
//! - `MUST` be the one extension table the crate and its callers read
//!   (mechanism: `Stage::Source`, `Stage::TypeScript::Entry::LanguageOf::Fn`,
//!   `Maintain`'s `Process::File`).
//!
//! ## Limits
//!
//! - Does not read the file or check its contents.
//! - Does not classify non-script assets (JSON, Markdown, TOML).
//!
//! Because: every consumer that asks "is this Rust or a script" must agree on
//! the extension set, so the table lives in one file.

/// The source kinds the inliner understands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContractLanguage {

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

pub mod Of;
