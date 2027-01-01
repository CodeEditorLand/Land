//! # Hosted::Glob::Match_Segments: cached `**`-aware path-segment matching
//!
//! ## Contract
//!
//! - `Fn(<Pattern>, <Entry>) -> bool`: matches a `/`-split pattern against a
//!   `/`-split entry. A `**` segment matches zero or more entry segments; any
//!   other segment matches exactly one entry segment through
//!   `super::Match_Escaped::Fn` (so `*`, `?` and `\` escapes apply within a
//!   segment). An empty pattern matches only an empty entry.
//! - `MUST` be total: no recursion, no panic, and case-sensitive.
//! - `MUST` run a dynamic-programming table over segments (no backtracking) and
//!   reuse the bounded compiled-segment cache for each non-`**` segment.
//!
//! ## Limits
//!
//! - `**` is recognised only as a whole unescaped segment; `\*\*` is a literal
//!   two-star segment.
//! - No character classes or brace alternation; callers split the pattern and
//!   entry on `/` themselves.

/// Whether `/`-split `Entry` matches `Pattern`, where `**` spans segments.
pub fn Fn(Pattern: &[&str], Entry: &[&str]) -> bool {
	let Width = Pattern.len();

	// `Current[Index]` is whether the first `Index` pattern segments match the
	// entry prefix consumed so far. A `**` segment may consume zero entries.
	let mut Current: Vec<bool> = vec![false; Width + 1];

	Current[0] = true;

	for Index in 1..=Width {
		if Pattern[Index - 1] == "**" {
			Current[Index] = Current[Index - 1];
		}
	}

	let mut Next: Vec<bool> = vec![false; Width + 1];

	for Segment in Entry {
		Next[0] = false;

		for Index in 1..=Width {
			let Wanted = Pattern[Index - 1];

			Next[Index] = if Wanted == "**" {
				// Zero more entries (`Next[Index - 1]`) or one more entry
				// consumed by the same `**` (`Current[Index]`).
				Next[Index - 1] || Current[Index]
			} else {
				Current[Index - 1]
					&& super::Cache::Fn(Wanted, true).Matches(Segment)
			};
		}

		std::mem::swap(&mut Current, &mut Next);
	}

	Current[Width]
}
