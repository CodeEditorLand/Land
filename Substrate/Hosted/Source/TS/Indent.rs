//! # Hosted::TS::Indent: tab-indent every non-empty line
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Levels>) -> String`: indents every non-empty line by `Levels`
//!   tabs.
//!
//! ## Limits
//!
//! - Tabs only; it does not reindent existing leading whitespace.

/// Indents every non-empty line by `Levels` tabs.
pub fn Fn(Text:&str, Levels:usize) -> String {

	let Prefix = "\t".repeat(Levels);

	Text.lines()
		.map(|Line| {
			if Line.is_empty() {
				String::new()
			} else {
				format!("{Prefix}{Line}")
			}
		})
		.collect::<Vec<_>>()
		.join("\n")
}
