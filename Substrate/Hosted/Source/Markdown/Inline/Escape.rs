//! # Hosted::Markdown::Inline::Escape: Markdown inline punctuation escaping
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: escapes Markdown inline punctuation (`|`, `\`,
//!   `*`, `` ` ``, `~`) for prose.
//! - `MUST` escape `|` and `\` before the other characters are considered
//!   (mechanism: the per-character `match`).
//!
//! ## Limits
//!
//! - Does not escape `_`, `[`, `]`, `(` or `)`.
//! - Does not escape HTML.

/// Escapes Markdown inline punctuation for a prose cell.
pub fn Fn(Text:&str) -> String {

	Text.chars()
		.flat_map(|Each| {
			match Each {
				'|' => vec!['\\', '|'],

				'\\' => vec!['\\', '\\'],

				'*' | '`' | '~' => vec!['\\', Each],

				Other => vec![Other],
			}
		})
		.collect()
}
