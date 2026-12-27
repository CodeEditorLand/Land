//! # Hosted::Glob::Match: iterative `*` / `?` wildcard matching
//!
//! ## Contract
//!
//! - `Fn(<Pattern>, <Text>) -> bool`: whole-text match with `*` (any run) and
//!   `?` (one character); all other characters are literal.
//! - `MUST` never panic: empty pattern matches only empty text, `*` matches the
//!   empty text, and a trailing run of `*` is accepted.
//!
//! ## Limits
//!
//! - Iterative backtracking on the most recent `*`; no recursion and no pattern
//!   compilation cache.

/// Whether `Text` matches `Pattern`, where `*` is any run and `?` one char.
pub fn Fn(Pattern:&str, Text:&str) -> bool {
	let Pattern:Vec<char> = Pattern.chars().collect();

	let Text:Vec<char> = Text.chars().collect();

	let (mut PatternIndex, mut TextIndex) = (0usize, 0usize);

	let (mut Star, mut Mark) = (usize::MAX, 0usize);

	while TextIndex < Text.len() {
		if PatternIndex < Pattern.len()
			&& (Pattern[PatternIndex] == '?'
				|| Pattern[PatternIndex] == Text[TextIndex])
		{
			PatternIndex += 1;

			TextIndex += 1;
		} else if PatternIndex < Pattern.len() && Pattern[PatternIndex] == '*' {
			Star = PatternIndex;

			Mark = TextIndex;

			PatternIndex += 1;
		} else if Star != usize::MAX {
			PatternIndex = Star + 1;

			Mark += 1;

			TextIndex = Mark;
		} else {
			return false;
		}
	}

	while PatternIndex < Pattern.len() && Pattern[PatternIndex] == '*' {
		PatternIndex += 1;
	}

	PatternIndex == Pattern.len()
}
