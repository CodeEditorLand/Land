//! # Style::Blank::Insert: whether a blank line follows a line
//!
//! ## Contract
//!
//! - `Fn(State:&State::BlankStateRow, Last:Option<char>, Next:&str,
//!   OpenBraceMaxDepth:usize) -> bool` MUST return whether a blank line follows
//!   a line that ended with `Last` before `Next`.
//! - `MUST` return `false` when `Last` is `None`, `Next` is blank, or `Next`
//!   starts with a closing delimiter or a chain (mechanism: early return,
//!   `Closing`, `Chain`).
//!
//! ## Limits
//!
//! - Decides boundaries only; the dialect scanner decides which delimiters are
//!   code.

/// Whether a blank line follows a line that ended with `Last`.
pub fn Fn(
	State: &super::State::BlankStateRow,

	Last: Option<char>,

	Next: &str,

	OpenBraceMaxDepth: usize,
) -> bool {
	let Last = match Last {
		Some(Last) => Last,

		None => return false,
	};

	if Next.trim().is_empty() {
		return false;
	}

	if super::Closing::Fn(Next) || super::Chain::Fn(Next) {
		return false;
	}

	match Last {
		';' | '}' | ')' => {
			if State.Paren == 0 {
				return true;
			}

			match State.Stack.last() {
				Some(Open) => return State.Brace - Open > 0,

				None => return false,
			}
		},

		',' => {
			if State.Paren == 0 {
				return true;
			}

			match State.Stack.last() {
				Some(Open) => return State.Brace - Open == 0,

				None => return false,
			}
		},

		'{' => {
			if State.Paren == 0 {
				return State.Brace <= OpenBraceMaxDepth as i64;
			}
		},

		_ => {},
	}

	false
}
