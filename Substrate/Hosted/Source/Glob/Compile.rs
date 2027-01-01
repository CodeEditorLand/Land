//! # Hosted::Glob::Compile: a compiled, linear-time wildcard pattern
//!
//! ## Contract
//!
//! - `Fn(<Pattern>, <Escaped>) -> Pattern`: compiles `*` (any run), `?` (one
//!   character) and, when `Escaped` is true, `\` escapes (`\*`, `\?`, `\\` and
//!   any other escaped character match literally; a trailing `\` is a literal
//!   backslash).
//! - `Pattern::Matches(<Text>) -> bool`: whole-text, case-sensitive match over
//!   Unicode scalar values using a dynamic-programming table, never recursive
//!   backtracking.
//! - `MUST` be total and bounded: `O(pattern tokens * text characters)` time,
//!   `O(pattern tokens)` extra space, no panic for any input.
//!
//! ## Limits
//!
//! - No character classes or brace alternation; `globset` callers keep their
//!   richer grammar.
//! - Consecutive `*` tokens are collapsed at compile time.

/// A compiled wildcard pattern.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern {
	Tokens: Vec<Token>,
}

/// One compiled pattern token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Token {
	/// A literal Unicode scalar value.
	Literal(char),

	/// Exactly one arbitrary Unicode scalar value (`?`).
	Any,

	/// Zero or more arbitrary Unicode scalar values (`*`).
	Star,
}

/// Compiles `Pattern` into a reusable matcher.
pub fn Fn(Pattern: &str, Escaped: bool) -> Pattern {
	let mut Tokens: Vec<Token> = Vec::new();

	let mut Characters = Pattern.chars();

	while let Some(Character) = Characters.next() {
		match Character {
			'*' => {
				if Tokens.last() != Some(&Token::Star) {
					Tokens.push(Token::Star);
				}
			},

			'?' => Tokens.push(Token::Any),

			'\\' if Escaped => {
				match Characters.next() {
					Some(EscapedCharacter) => {
						Tokens.push(Token::Literal(EscapedCharacter));
					},

					None => Tokens.push(Token::Literal('\\')),
				}
			},

			Other => Tokens.push(Token::Literal(Other)),
		}
	}

	Pattern { Tokens }
}

impl Pattern {
	/// Whether `Text` matches this compiled pattern in full.
	pub fn Matches(&self, Text: &str) -> bool {
		let Width = self.Tokens.len();

		// `Current[Index]` is whether the first `Index` tokens match the text
		// prefix consumed so far. A `Star` may consume zero characters, so it
		// inherits the previous token's reachability before any text is read.
		let mut Current: Vec<bool> = vec![false; Width + 1];

		Current[0] = true;

		for Index in 1..=Width {
			if self.Tokens[Index - 1] == Token::Star {
				Current[Index] = Current[Index - 1];
			}
		}

		let mut Next: Vec<bool> = vec![false; Width + 1];

		for Character in Text.chars() {
			Next[0] = false;

			for Index in 1..=Width {
				Next[Index] = match self.Tokens[Index - 1] {
					Token::Star => {
						// Zero characters (`Next[Index - 1]`) or one more
						// character consumed by the same star
						// (`Current[Index]`).
						Next[Index - 1] || Current[Index]
					},

					Token::Any => Current[Index - 1],

					Token::Literal(Wanted) => {
						Current[Index - 1] && Wanted == Character
					},
				};
			}

			std::mem::swap(&mut Current, &mut Next);
		}

		Current[Width]
	}
}
