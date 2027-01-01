//! # Reactor::Schema::Signature::Parse: split signature text into parameters and return
//!
//! ## Contract
//!
//! - `Parse(raw)` MUST find the first `(` outside comments and quoted strings
//!   (skipping any leading method or function name, even a quoted method name
//!   containing parentheses), match its closing `)` while skipping comments and
//!   quoted strings, split the inner text at top-level commas, and read the
//!   return type after the top-level `:` following the closing `)`.
//! - Malformed input (no `(`, no matching `)`, no return `:`) MUST yield empty
//!   `returns` and `ReturnKind::Unknown`, with whatever parameters could be
//!   parsed, and MUST NOT panic.
//!
//! ## Limits
//!
//! - Arrow `=>` does not close an angle bracket; other operator-like `>` uses
//!   are not expected in type text and are treated as angle closers.
//! - Template literal types are skipped as quoted strings up to the next
//!   backtick, so nested interpolations are not parsed.

use super::super::{Param, ReturnKind};

/// One scanner step: either a structural character or a skipped region.
enum Step {
	/// The scanner skipped a comment or quoted string and resumed at this byte.
	Skip(usize),

	/// A regular character at the current byte with the next byte offset.
	Char(char, usize),
}

impl super::Signature {
	/// Parse a signature text without panicking on malformed input.
	pub fn Parse(raw: &str) -> Self {
		let Trimmed = raw.trim();

		let Some(Open) = Find_Open(Trimmed) else {
			return Self::Unparsed(raw);
		};

		let Some(Close) = Matching_Close(Trimmed, Open) else {
			return Self::Unparsed(raw);
		};

		let Params = Split_Params(&Trimmed[Open + 1..Close]);

		let Tail = Trimmed[Close + 1..].trim_start();

		let (Returns, Return_Kind) = match Tail.strip_prefix(':') {
			Some(After) => {
				let Type = After.trim();

				(Type.to_string(), ReturnKind::Classify(Type))
			},

			None => (String::new(), ReturnKind::Unknown),
		};

		Self {
			params: Params,

			returns: Returns,

			return_kind: Return_Kind,

			raw: raw.to_string(),
		}
	}

	/// The result for text without a usable parameter list.
	fn Unparsed(raw: &str) -> Self {
		Self {
			params: Vec::new(),

			returns: String::new(),

			return_kind: ReturnKind::Unknown,

			raw: raw.to_string(),
		}
	}
}

/// Find the first `(` outside comments and quoted strings.
fn Find_Open(Text: &str) -> Option<usize> {
	let mut Index = 0usize;

	while Index < Text.len() {
		match Next_Step(Text, Index) {
			Step::Skip(Next) => Index = Next,

			Step::Char('(', Next) => return Some(Index),

			Step::Char(_, Next) => Index = Next,
		}
	}

	None
}

/// Find the `)` matching the `(` at `Open`, skipping comments and strings.
fn Matching_Close(Text: &str, Open: usize) -> Option<usize> {
	let mut Index = Open + 1;

	let mut Depth: usize = 1;

	while Index < Text.len() {
		match Next_Step(Text, Index) {
			Step::Skip(Next) => Index = Next,

			Step::Char(Character, Next) => {
				match Character {
					'(' => Depth += 1,

					')' => {
						Depth -= 1;

						if Depth == 0 {
							return Some(Index);
						}
					},

					_ => {},
				}

				Index = Next;
			},
		}
	}

	None
}

/// Split parameter text at top-level commas and parse each piece.
fn Split_Params(Inner: &str) -> Vec<Param> {
	let mut Params: Vec<Param> = Vec::new();

	let mut Start = 0usize;

	let mut Index = 0usize;

	let mut Angle: usize = 0;

	let mut Paren: usize = 0;

	let mut Brace: usize = 0;

	let mut Bracket: usize = 0;

	while Index < Inner.len() {
		match Next_Step(Inner, Index) {
			Step::Skip(Next) => Index = Next,

			Step::Char(Character, Next) => {
				match Character {
					'<' => Angle += 1,

					'>' => {
						// An arrow `=>` closes no angle bracket.
						let Arrow =
							Inner[..Index].trim_end().chars().next_back()
								== Some('=');

						if !Arrow && Angle > 0 {
							Angle -= 1;
						}
					},

					'(' => Paren += 1,

					')' => Paren = Paren.saturating_sub(1),

					'{' => Brace += 1,

					'}' => Brace = Brace.saturating_sub(1),

					'[' => Bracket += 1,

					']' => Bracket = Bracket.saturating_sub(1),

					',' if Angle == 0
						&& Paren == 0
						&& Brace == 0
						&& Bracket == 0 =>
					{
						if let Some(Param) = Parse_Param(&Inner[Start..Index]) {
							Params.push(Param);
						}

						Start = Next;
					},

					_ => {},
				}

				Index = Next;
			},
		}
	}

	if Start < Inner.len() {
		if let Some(Param) = Parse_Param(&Inner[Start..]) {
			Params.push(Param);
		}
	}

	Params
}

/// Parse one parameter piece into its name, optional/rest flags and type text.
fn Parse_Param(Piece: &str) -> Option<Param> {
	let Trimmed = Piece.trim();

	if Trimmed.is_empty() {
		return None;
	}

	let (Rest, Rest_Flag) = match Trimmed.strip_prefix("...") {
		Some(Remainder) => (Remainder.trim_start(), true),

		None => (Trimmed, false),
	};

	let (Name_Part, Type_Part) = match Find_Top_Level_Colon(Rest) {
		Some(Colon) => (&Rest[..Colon], Some(Rest[Colon + 1..].trim())),

		None => (Rest, None),
	};

	let mut Name = Name_Part.trim();

	let mut Optional = false;

	if let Some(Stripped) = Name.strip_suffix('?') {
		Optional = true;

		Name = Stripped.trim_end();
	}

	Some(Param {
		name: Name.to_string(),
		ty: Type_Part.unwrap_or("").to_string(),
		optional: Optional,
		rest: Rest_Flag,
	})
}

/// Find the first `:` outside `<>`, `()`, `{}` and `[]` nesting.
fn Find_Top_Level_Colon(Text: &str) -> Option<usize> {
	let mut Index = 0usize;

	let mut Angle: usize = 0;

	let mut Paren: usize = 0;

	let mut Brace: usize = 0;

	let mut Bracket: usize = 0;

	while Index < Text.len() {
		match Next_Step(Text, Index) {
			Step::Skip(Next) => Index = Next,

			Step::Char(Character, Next) => {
				match Character {
					'<' => Angle += 1,

					'>' => {
						if !(Text[..Index].trim_end().chars().next_back()
							== Some('='))
							&& Angle > 0
						{
							Angle -= 1;
						}
					},

					'(' => Paren += 1,

					')' => Paren = Paren.saturating_sub(1),

					'{' => Brace += 1,

					'}' => Brace = Brace.saturating_sub(1),

					'[' => Bracket += 1,

					']' => Bracket = Bracket.saturating_sub(1),

					':' if Angle == 0
						&& Paren == 0
						&& Brace == 0
						&& Bracket == 0 =>
					{
						return Some(Index);
					},

					_ => {},
				}

				Index = Next;
			},
		}
	}

	None
}

/// Advance one scanner step, skipping comments and quoted strings.
fn Next_Step(Text: &str, Index: usize) -> Step {
	let Rest = &Text[Index..];

	let Some(Character) = Rest.chars().next() else {
		return Step::Skip(Text.len());
	};

	if Rest.starts_with("/*") {
		return Step::Skip(Skip_Block_Comment(Text, Index));
	}

	if Rest.starts_with("//") {
		return Step::Skip(match Rest.find('\n') {
			Some(Offset) => Index + Offset + 1,

			None => Text.len(),
		});
	}

	if Character == '\'' || Character == '"' || Character == '`' {
		return Step::Skip(Skip_Quoted(Text, Index, Character));
	}

	Step::Char(Character, Index + Character.len_utf8())
}

/// Return the byte offset just after the `*/` closing a block comment.
fn Skip_Block_Comment(Text: &str, Start: usize) -> usize {
	match Text[Start + 2..].find("*/") {
		Some(Offset) => Start + 2 + Offset + 2,

		None => Text.len(),
	}
}

/// Return the byte offset just after the closing quote of a quoted region.
fn Skip_Quoted(Text: &str, Start: usize, Quote: char) -> usize {
	let mut Index = Start + Quote.len_utf8();

	while Index < Text.len() {
		let Some(Character) = Text[Index..].chars().next() else {
			break;
		};

		if Character == '\\' {
			Index += 1;

			if Index < Text.len() {
				if let Some(Escaped) = Text[Index..].chars().next() {
					Index += Escaped.len_utf8();
				}
			}

			continue;
		}

		Index += Character.len_utf8();

		if Character == Quote {
			return Index;
		}
	}

	Text.len()
}
