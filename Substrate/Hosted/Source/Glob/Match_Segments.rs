//! # Hosted::Glob::Match_Segments: `**`-aware path-segment matching
//!
//! ## Contract
//!
//! - `Fn(<Pattern>, <Entry>) -> bool`: matches a `/`-split pattern against a
//!   `/`-split entry. A `**` segment matches zero or more entry segments; any
//!   other segment matches exactly one entry segment through
//!   `super::Match_Escaped::Fn` (so `*`, `?` and `\` escapes apply within a
//!   segment). An empty pattern matches only an empty entry.
//! - `MUST` be iterative and total: no recursion, no panic, and case-sensitive.
//!
//! ## Limits
//!
//! - `**` is recognised only as a whole unescaped segment; `\*\*` is a literal
//!   two-star segment.
//! - No character classes or brace alternation; callers split the pattern and
//!   entry on `/` themselves.

/// Whether `/`-split `Entry` matches `Pattern`, where `**` spans segments.
pub fn Fn(Pattern:&[&str], Entry:&[&str]) -> bool {
	let (mut PatternIndex, mut EntryIndex) = (0usize, 0usize);

	let (mut Star, mut Mark) = (usize::MAX, 0usize);

	while EntryIndex < Entry.len() {
		if PatternIndex < Pattern.len() && Pattern[PatternIndex] == "**" {
			Star = PatternIndex;

			Mark = EntryIndex;

			PatternIndex += 1;
		} else if PatternIndex < Pattern.len()
			&& super::Match_Escaped::Fn(
				Pattern[PatternIndex],
				Entry[EntryIndex],
			) {
			PatternIndex += 1;

			EntryIndex += 1;
		} else if Star != usize::MAX {
			Mark += 1;

			EntryIndex = Mark;

			PatternIndex = Star + 1;
		} else {
			return false;
		}
	}

	while PatternIndex < Pattern.len() && Pattern[PatternIndex] == "**" {
		PatternIndex += 1;
	}

	PatternIndex == Pattern.len()
}
