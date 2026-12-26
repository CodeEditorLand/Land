//! # Factory::Expand::ImportAt: match a lexeme import
//!
//! ## Contract
//!
//! - `Fn(<Tokens>, <Start>) -> Option<usize>`: matches a top-level `use
//!   Lexeme::L;` item (optionally preceded by a visibility) at `Start` and
//!   returns the index one past its `;`.
//!
//! ## Limits
//!
//! - Private to `Expand`; a braced list, glob or `as` alias is left untouched.

/// Match a lexeme import at `Start`, returning the index one past its `;`.
pub(super) fn Fn(Tokens:&[Pm_Tree], Start:usize) -> Option<usize> {
	let mut Index = Start;

	if matches!(Tokens.get(Index), Some(Pm_Tree::Ident(Each)) if Each == "pub")
	{
		Index += 1;

		if matches!(Tokens.get(Index), Some(Pm_Tree::Group(_))) {
			Index += 1;
		}
	}

	if !matches!(Tokens.get(Index), Some(Pm_Tree::Ident(Each)) if Each == "use")
	{
		return None;
	}

	Index += 1;

	let mut Parts:Vec<String> = Vec::new();

	let mut Saw_Lexeme = false;

	while Index < Tokens.len() {
		match &Tokens[Index] {
			Pm_Tree::Ident(Each) => {
				let Text = Each.to_string();

				if Text == "as" {
					return None;
				}

				if Text == "Lexeme" {
					Saw_Lexeme = true;
				}

				Parts.push(Text);

				Index += 1;
			},

			Pm_Tree::Punct(Each) if Each.as_char() == ':' => {
				Index += 1;
			},

			Pm_Tree::Punct(Each) if Each.as_char() == ';' => {
				let Ends_In_L = Parts.last().map(String::as_str) == Some("L");

				return match Saw_Lexeme && Ends_In_L {
					true => Some(Index + 1),

					false => None,
				};
			},

			_ => return None,
		}
	}

	None
}

use proc_macro2::TokenTree as Pm_Tree;
