//! # Hosted::Glob::Escape: quote literal text for an escaped glob pattern
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: prefixes every `\`, `*` and `?` with `\` so the
//!   result matches `<Text>` literally through `Match_Escaped::Fn` or
//!   `Match_Segments::Fn`; every other character passes through unchanged.
//! - `MUST` round-trip: `Match_Escaped::Fn(&Escape::Fn(Text), Text)` is true
//!   and the escaped pattern matches no other text.
//!
//! ## Limits
//!
//! - Only the `*`, `?` and `\` grammar of `Hosted::Glob` is escaped; `[`, `]`,
//!   `{` and `}` are literal in this grammar and stay as written.

/// Escapes literal text so it matches itself as an escaped glob pattern.
pub fn Fn(Text: &str) -> String {
	let mut Out = String::with_capacity(Text.len());

	for Character in Text.chars() {
		if matches!(Character, '\\' | '*' | '?') {
			Out.push('\\');
		}

		Out.push(Character);
	}

	Out
}
