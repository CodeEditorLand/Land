//! # Style::Blank::TypeScript::Info: one line's OXC projection
//!
//! ## Contract
//!
//! - `TypeScriptInfo` records what one line did, as read from the OXC parse:
//!   `Paren` and `Brace` deltas, the last code character, comment/string/import
//!   flags.
//!
//! ## Limits
//!
//! - A plain value; `Read::Fn` fills it.

/// What one line did, as read from the OXC parse.
#[derive(Debug, Clone, Default)]
pub(super) struct TypeScriptInfo {
	/// How many parentheses the line opened, less how many it closed.
	pub(super) Paren: i64,

	/// How many braces the line opened, less how many it closed.
	pub(super) Brace: i64,

	/// The last code character on the line, or none for a blank line.
	pub(super) Last: Option<char>,

	/// Whether the line ends inside a `/* */` comment.
	pub(super) Block: bool,

	/// Whether the line ends inside a string or template literal token.
	pub(super) String: bool,

	/// Whether the line is a comment line or starts inside a block comment.
	pub(super) Comment: bool,

	/// Whether the line is inside a multiline `import`/`export { ... }` block.
	pub(super) InImport: bool,
}
