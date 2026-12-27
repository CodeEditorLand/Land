//! # Hosted::Glob::Match_Escaped: iterative `*` / `?` matching with escapes
//!
//! ## Contract
//!
//! - `Fn(<Pattern>, <Text>) -> bool`: whole-text match where `*` matches any
//!   run of zero or more characters, `?` matches exactly one character, and `\`
//!   followed by another character matches that character literally (`\*`,
//!   `\?`, `\\`). A trailing `\` is a literal backslash.
//! - `MUST` never panic: an empty pattern matches only empty text, `*` matches
//!   the empty text, and a trailing run of `*` is accepted.
//! - `MUST` compare Unicode scalar values, not bytes, and match
//!   case-sensitively.
//!
//! ## Limits
//!
//! - No character classes, brace alternation or path-segment semantics; use
//!   `super::Match_Segments` for `/`-separated `**` patterns and `globset`
//!   callers for full shell syntax.
//! - Iterative backtracking on the most recent `*`; no recursion and no pattern
//!   compilation cache.

/// Whether `Text` matches `Pattern`, with `*`, `?` and `\` escapes.
pub fn Fn(Pattern:&str, Text:&str) -> bool {
	if Pattern == "*" {
		return true;
	}

	let Pattern:Vec<char> = Pattern.chars().collect();

	let Text:Vec<char> = Text.chars().collect();

	let (mut PatternIndex, mut TextIndex) = (0usize, 0usize);

	let (mut Star, mut Mark) = (usize::MAX, 0usize);

	while TextIndex < Text.len() {
		if PatternIndex < Pattern.len() {
			let Token = Pattern[PatternIndex];

			if Token == '\\' && PatternIndex + 1 < Pattern.len() {
				if Text[TextIndex] == Pattern[PatternIndex + 1] {
					PatternIndex += 2;

					TextIndex += 1;

					continue;
				}
			} else if Token == '?' {
				PatternIndex += 1;

				TextIndex += 1;

				continue;
			} else if Token == '*' {
				while PatternIndex < Pattern.len()
					&& Pattern[PatternIndex] == '*'
				{
					PatternIndex += 1;
				}

				Star = PatternIndex;

				Mark = TextIndex;

				continue;
			} else if Token == Text[TextIndex] {
				PatternIndex += 1;

				TextIndex += 1;

				continue;
			}
		}

		if Star == usize::MAX {
			return false;
		}

		Mark += 1;

		TextIndex = Mark;

		PatternIndex = Star;
	}

	while PatternIndex < Pattern.len() && Pattern[PatternIndex] == '*' {
		PatternIndex += 1;
	}

	PatternIndex == Pattern.len()
}
