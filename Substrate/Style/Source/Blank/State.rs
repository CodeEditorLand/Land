//! # Style::Blank::State: the depth a line leaves behind
//!
//! ## Contract
//!
//! - `BlankStateRow` records the depth one line leaves behind: `Block`,
//!   `Paren`, `Brace`, `Import`, `InImport` and the `Stack` of brace depths at
//!   each open parenthesis.
//!
//! ## Limits
//!
//! - A plain value; `Step::Fn` owns the update.

/// The depth a line leaves behind for the next one.
#[derive(Debug, Clone, Default)]
pub struct BlankStateRow {
	/// Whether the previous line ended inside a `/* */` comment.
	pub Block: bool,

	/// How many parentheses are open.
	pub Paren: i64,

	/// How many braces are open.
	pub Brace: i64,

	/// How many braces the open `use`/`import` block has.
	pub Import: i64,

	/// Whether a `use`/`import` block is open.
	pub InImport: bool,

	/// The brace depth at each open parenthesis, oldest first.
	pub Stack: Vec<i64>,
}
