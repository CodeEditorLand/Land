//! # Style::Blank: the blank line a statement boundary earns
//!
//! ## Contract
//!
//! - `State`: the depth one line leaves behind: `Block`, `Paren`, `Brace`,
//!   `Import`, `InImport` and the `Stack` of brace depths at each open
//!   parenthesis.
//! - `Scan`: what one line did: `Paren` and `Brace` deltas, the last code
//!   character `Last`, and whether it ends inside a `Block` comment or a
//!   `String`.
//! - `Step(State:&mut State, Scan:&Scan)`: apply one line's deltas to the depth
//!   state, recording the brace depth at each open parenthesis before the
//!   line's own brace delta.
//! - `Insert(State:&State, Last:Option<char>, Next:&str,
//!   OpenBraceMaxDepth:usize) -> bool`: whether a blank line follows a line
//!   that ended with `Last` before `Next`.
//! - `Closing(Line:&str) -> bool` and `Chain(Line:&str) -> bool`: whether the
//!   line continues the previous thought (a leading `}`, `)`, `]`, `,`, `;` or
//!   `.`).
//! - `MUST` return `false` from `Insert` when `Last` is `None`, `Next` is
//!   blank, or `Next` starts with a closing delimiter or a chain (mechanism:
//!   early return, `Closing`, `Chain`).
//! - `MUST` return `true` from `Insert` after `;`, `}` or `)` only at paren
//!   depth zero or when the brace depth exceeds the enclosing call's opening
//!   brace depth, after `,` only at paren depth zero or at the enclosing call's
//!   own brace depth, and after `{` only at paren depth zero and brace depth at
//!   most `OpenBraceMaxDepth` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Decides boundaries only; the language scanner in `TypeScript` decides
//!   which delimiters are code.
//! - Does not remove an existing blank line.
//!
//! Cohesive mechanism: `State`, `Scan`, `Step`, `Insert`, `Closing` and
//! `Chain` share the depth state the dialect scanner feeds; splitting them
//! would separate the rule from the state it reads.
//!
//! Because: Prettier decides a line's shape, not its breathing room, so the
//! boundary is inserted before the program folds it into its own layout.

use std::cmp::max;

pub mod TypeScript;

/// The depth a line leaves behind for the next one.
#[derive(Debug, Clone, Default)]
pub struct State {

	/// Whether the previous line ended inside a `/* */` comment.
	pub Block:bool,

	/// How many parentheses are open.
	pub Paren:i64,

	/// How many braces are open.
	pub Brace:i64,

	/// How many braces the open `use`/`import` block has.
	pub Import:i64,

	/// Whether a `use`/`import` block is open.
	pub InImport:bool,

	/// The brace depth at each open parenthesis, oldest first.
	pub Stack:Vec<i64>,
}

/// What one line did to the depths.
#[derive(Debug, Clone, Default)]
pub struct Scan {

	/// How many parentheses the line opened, less how many it closed.
	pub Paren:i64,

	/// How many braces the line opened, less how many it closed.
	pub Brace:i64,

	/// The last code character on the line, or none for a blank line.
	pub Last:Option<char>,

	/// Whether the line ends inside a `/* */` comment.
	pub Block:bool,

	/// Whether the line ends inside a string, a character or a raw string.
	pub String:bool,
}

/// Apply one line's deltas to the depth state.
///
/// The stack records the brace depth at each open parenthesis, so a comma
/// or a closer can ask how deep the enclosing call is. The push happens
/// before the line's own brace delta is applied, which is what makes the
/// relative depth of a `{` opened by the same line zero.
pub fn Step(State:&mut State, Scan:&Scan) {

	let Close = max(0, -Scan.Paren);

	for _ in 0..Close {
		State.Stack.pop();
	}

	let Open = max(0, Scan.Paren);

	for _ in 0..Open {
		State.Stack.push(State.Brace);
	}

	State.Paren = max(0, State.Paren + Scan.Paren);

	State.Brace = max(0, State.Brace + Scan.Brace);
}

/// Whether a blank line follows a line that ended with `Last`.
pub fn Insert(
	State:&State,

	Last:Option<char>,

	Next:&str,

	OpenBraceMaxDepth:usize,
) -> bool {

	let Last = match Last {
		Some(Last) => Last,

		None => return false,
	};

	if Next.trim().is_empty() {
		return false;
	}

	if Closing(Next) || Chain(Next) {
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

/// Whether `Line` begins with a delimiter that continues the previous line.
pub fn Closing(Line:&str) -> bool {

	match Line.trim_start().chars().next() {
		Some('}') | Some(')') | Some(']') | Some(',') | Some(';') => true,

		_ => false,
	}
}

/// Whether `Line` begins with a chain call.
pub fn Chain(Line:&str) -> bool { Line.trim_start().starts_with('.') }
