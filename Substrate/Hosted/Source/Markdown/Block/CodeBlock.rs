//! # Hosted::Markdown::Block::CodeBlock: a fenced code block
//!
//! ## Contract
//!
//! - `Fn(<Language>, <Code>) -> String`: a fenced block with trailing newlines
//!   in `<Code>` trimmed.
//! - `MUST` trim trailing newlines before fencing (mechanism:
//!   `trim_end_matches('\n')`).
//!
//! ## Limits
//!
//! - Does not escape backtick fences inside `<Code>`.
//! - An empty language renders an opening fence with no info string.

/// Renders a fenced code block; trailing newlines in `Code` are trimmed.
pub fn Fn(Language: &str, Code: &str) -> String {
	let Body = Code.trim_end_matches('\n');

	format!("```{Language}\n{Body}\n```")
}
