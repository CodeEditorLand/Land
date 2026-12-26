//! # Reactor::Codec::Shape::Parse: tolerant type-text to shape parser
//!
//! ## Contract
//!
//! - `Parse(text)` is total: every input yields a `Shape` and nothing panics,
//!   including unterminated brackets, quotes, comments and deeply nested text.
//! - Comments are stripped before scanning; quoted strings are skipped while
//!   looking for separators.
//! - String literal types decode single-character escapes plus `\xHH`, `\uHHHH`
//!   (including surrogate pairs) and `\u{...}` code-point escapes.
//! - Numeric literal types accept decimal, `0x`, `0b` and `0o` forms with `_`
//!   separators between digits; numeric property names are accepted.
//! - Function types are recognized before union/intersection splitting so the
//!   return type of `(a: string) => void | T` is the whole union.
//! - Recursion is capped at `MAX_DEPTH`; deeper input degrades to `Unknown`.
//!
//! ## Limits
//!
//! - No type resolution: aliases, conditional types, mapped types, template
//!   literal types, `keyof`, `typeof` and utility wrappers stay permissive
//!   (`UnknownNamed` or `Unknown`).
//! - `extends` is only treated as a conditional when it appears at top level
//!   followed by a top-level `?`.

use super::{super::MAX_DEPTH, Shape};

/// Parse type text into a structural shape.
pub fn Parse(Text:&str) -> Shape { Parse_At(Text, 0) }

/// Depth-capped recursive parser.
fn Parse_At(Text:&str, Depth:usize) -> Shape {
	if Depth > MAX_DEPTH {
		return Shape::Unknown;
	}

	let Cleaned = Strip_Comments(Text);

	let Trimmed = Cleaned.trim();

	if Trimmed.is_empty() {
		return Shape::Unknown;
	}

	// A leading `|` or `&` is allowed by TypeScript; drop any leading bars.
	let mut S = Trimmed.trim_start_matches(|Character:char| {
		Character == '|' || Character == '&' || Character.is_whitespace()
	});

	if S.is_empty() {
		return Shape::Unknown;
	}

	// Conditional types cannot be validated structurally: keep them opaque.
	if Is_Conditional(S) {
		return Shape::UnknownNamed(S.to_string());
	}

	// `=>` binds looser than `|` and `&`: a function's return type is the whole
	// remainder, including any union.
	if Has_Top_Level_Arrow(S) {
		if let Some(Function) = Try_Function(S, Depth) {
			return Function;
		}
	}

	// Top-level union.
	let Union_Parts:Vec<&str> = Split_Top_Level(S, &['|']);

	let Union_Non_Empty:Vec<&str> = Union_Parts
		.iter()
		.map(|Part| Part.trim())
		.filter(|Part| !Part.is_empty())
		.collect();

	if Union_Non_Empty.len() > 1 {
		let Shapes:Vec<Shape> = Union_Non_Empty
			.iter()
			.map(|Part| Parse_At(Part, Depth + 1))
			.collect();

		return Flatten_Union(Shapes);
	}

	if let Some(Only) = Union_Non_Empty.first() {
		if *Only != S {
			S = *Only;
		}
	}

	// Top-level intersection.
	let Intersection_Parts:Vec<&str> = Split_Top_Level(S, &['&']);

	let Intersection_Non_Empty:Vec<&str> = Intersection_Parts
		.iter()
		.map(|Part| Part.trim())
		.filter(|Part| !Part.is_empty())
		.collect();

	if Intersection_Non_Empty.len() > 1 {
		let Shapes:Vec<Shape> = Intersection_Non_Empty
			.iter()
			.map(|Part| Parse_At(Part, Depth + 1))
			.collect();

		return Flatten_Intersection(Shapes);
	}

	if let Some(Only) = Intersection_Non_Empty.first() {
		if *Only != S {
			S = *Only;
		}
	}

	// `readonly` is a modifier, not part of the structural shape.
	if let Some(Rest) = Strip_Keyword(S, "readonly") {
		if Rest.is_empty() {
			return Shape::Unknown;
		}

		return Parse_At(Rest, Depth + 1);
	}

	// Type operators that cannot be validated structurally stay opaque.
	for Keyword in ["keyof", "typeof", "infer", "unique"] {
		if Strip_Keyword(S, Keyword).is_some() {
			return Shape::UnknownNamed(S.to_string());
		}
	}

	// Postfix array `T[]`; the bare `[]` is the empty tuple.
	if S == "[]" {
		return Shape::Tuple(Vec::new());
	}

	if S.ends_with("[]") && S.len() > 2 {
		let Inner = S[..S.len() - 2].trim_end();

		if !Inner.is_empty() {
			return Shape::Array(Box::new(Parse_At(Inner, Depth + 1)));
		}
	}

	// Parenthesized type: strip only when the opening paren closes at the end.
	if S.starts_with('(') {
		if let Some(Close) = Matching_Delimiter(S, 0, '(', ')') {
			if Close + 1 == S.len() {
				return Parse_At(&S[1..Close], Depth + 1);
			}
		}

		return Shape::Unknown;
	}

	// Primitives and keyword literals.
	match S {
		"any" => return Shape::Any,

		"unknown" => return Shape::Unknown,

		"never" => return Shape::Never,

		"null" => return Shape::Null,

		"undefined" => return Shape::Undefined,

		"void" => return Shape::Void,

		"boolean" => return Shape::Boolean,

		"number" => return Shape::Number,

		"string" => return Shape::String,

		"true" => return Shape::LiteralBoolean(true),

		"false" => return Shape::LiteralBoolean(false),

		"Disposable" => return Shape::Disposable,

		_ => {},
	}

	// String literal type.
	if S.starts_with('"') || S.starts_with('\'') {
		return match Parse_String_Literal(S) {
			Some((Value, End)) if S[End..].trim().is_empty() => {
				Shape::LiteralString(Value)
			},

			_ => Shape::Unknown,
		};
	}

	// Template literal types are opaque when terminated.
	if S.starts_with('`') {
		return match Parse_String_Literal(S) {
			Some((_, End)) if S[End..].trim().is_empty() => {
				Shape::UnknownNamed(S.to_string())
			},

			_ => Shape::Unknown,
		};
	}

	// Numeric literal type.
	if Is_Number_Literal(S) {
		return Shape::LiteralNumber(S.to_string());
	}

	// Tuple literal.
	if S.starts_with('[') {
		return Parse_Tuple(S, Depth);
	}

	// Object literal with fields and/or index signatures.
	if S.starts_with('{') {
		return Parse_Object_Type(S, Depth);
	}

	// Generic application or named reference.
	Parse_Named(S, Depth)
}

/// Whether `S` has a `=>` at top level.
fn Has_Top_Level_Arrow(S:&str) -> bool {
	Top_Level_Positions(S).into_iter().any(|Index| S[Index..].starts_with("=>"))
}

/// Whether `S` is a top-level conditional type `T extends U ? X : Y`.
fn Is_Conditional(S:&str) -> bool {
	let mut Seen_Extends = false;

	for Index in Top_Level_Positions(S) {
		let Rest = &S[Index..];

		if !Seen_Extends {
			if let Some(After) = Rest.strip_prefix("extends") {
				let Before = S[..Index].chars().next_back();

				let Next = After.chars().next();

				let Boundary_Before = Before
					.map_or(true, |Character| !Is_Ident_Continue(Character));

				let Boundary_After = Next
					.map_or(true, |Character| !Is_Ident_Continue(Character));

				if Boundary_Before && Boundary_After {
					Seen_Extends = true;
				}
			}
		} else if Rest.starts_with('?') {
			return true;
		}
	}

	false
}

/// Try to parse `S` as a function or constructor type.
fn Try_Function(S:&str, Depth:usize) -> Option<Shape> {
	let mut Rest = S;

	// Leading generic type parameters: `<T>(a: T) => T`.
	if Rest.starts_with('<') {
		let Close = Matching_Delimiter(Rest, 0, '<', '>')?;

		Rest = Rest[Close + 1..].trim_start();
	}

	// Constructor types `new (...) => T` share the parameter syntax; an
	// `abstract new` prefix is left to the opaque fallback.
	if let Some(After) = Rest.strip_prefix("new") {
		if After.chars().next().is_some_and(char::is_whitespace) {
			let Candidate = After.trim_start();

			if Candidate.starts_with('(') {
				Rest = Candidate;
			}
		}
	}

	if !Rest.starts_with('(') {
		return None;
	}

	let Close = Matching_Delimiter(Rest, 0, '(', ')')?;

	let After = Rest[Close + 1..].trim_start();

	let Return_Text = After.strip_prefix("=>")?;

	let Params = Parse_Param_Shapes(&Rest[1..Close], Depth + 1);

	let Returns = Parse_At(Return_Text, Depth + 1);

	Some(Shape::Function(Params, Box::new(Returns)))
}

/// Parse the parameter list of a function type into parameter shapes.
fn Parse_Param_Shapes(Inner:&str, Depth:usize) -> Vec<Shape> {
	let mut Shapes:Vec<Shape> = Vec::new();

	for Piece in Split_Top_Level(Inner, &[',']) {
		let Piece = Piece.trim();

		if Piece.is_empty() {
			continue;
		}

		// Rest marker: `...args: any[]`.
		let Piece =
			Piece.strip_prefix("...").map(str::trim_start).unwrap_or(Piece);

		let Type_Text = match Find_Top_Level_Colon(Piece) {
			Some(Colon) => Piece[Colon + 1..].trim(),

			None => Piece,
		};

		if Type_Text.is_empty() {
			Shapes.push(Shape::Unknown);
		} else {
			Shapes.push(Parse_At(Type_Text, Depth));
		}
	}

	Shapes
}

/// Parse a tuple literal `[A, B, ...]`; labeled elements use `name: Type`.
fn Parse_Tuple(S:&str, Depth:usize) -> Shape {
	let Some(Close) = Matching_Delimiter(S, 0, '[', ']') else {
		return Shape::Unknown;
	};

	if !S[Close + 1..].trim().is_empty() {
		return Shape::Unknown;
	}

	let Inner = &S[1..Close];

	if Inner.trim().is_empty() {
		return Shape::Tuple(Vec::new());
	}

	let mut Elements:Vec<Shape> = Vec::new();

	for Part in Split_Top_Level(Inner, &[',']) {
		let Part = Part.trim();

		if Part.is_empty() {
			continue;
		}

		// A rest tuple element has no fixed-length structural model.
		if Part.starts_with("...") {
			return Shape::UnknownNamed(S.to_string());
		}

		let Type_Text = match Split_Label(Part) {
			Some((_, Optional, Rest)) => {
				if Optional {
					return Shape::UnknownNamed(S.to_string());
				}

				Rest
			},

			None => Part,
		};

		Elements.push(Parse_At(Type_Text, Depth + 1));
	}

	Shape::Tuple(Elements)
}

/// Parse an object literal type with fields, method signatures and index
/// signatures.
fn Parse_Object_Type(S:&str, Depth:usize) -> Shape {
	let Some(Close) = Matching_Delimiter(S, 0, '{', '}') else {
		return Shape::Unknown;
	};

	if !S[Close + 1..].trim().is_empty() {
		return Shape::Unknown;
	}

	let Inner = &S[1..Close];

	let mut Fields:Vec<(String, Shape, bool)> = Vec::new();

	let mut Records:Vec<Shape> = Vec::new();

	for Member in Split_Members(Inner) {
		let Member = Member.trim();

		if Member.is_empty() {
			continue;
		}

		let Member = match Strip_Keyword(Member, "readonly") {
			Some(Rest) if !Rest.is_empty() => Rest,

			_ => Member,
		};

		if Member.is_empty() {
			continue;
		}

		// Construct signatures `new (...) : T` have no structural field model.
		if let Some(After) = Member.strip_prefix("new") {
			if After.is_empty()
				|| After.chars().next().is_some_and(|Character| {
					Character.is_whitespace()
						|| Character == '('
						|| Character == '<'
				}) {
				return Shape::UnknownNamed(S.to_string());
			}
		}

		// Index signature `[key: string]: T` or mapped type `[K in ...]: T`.
		if Member.starts_with('[') {
			let Some(Bracket_Close) = Matching_Delimiter(Member, 0, '[', ']')
			else {
				return Shape::UnknownNamed(S.to_string());
			};

			let After = Member[Bracket_Close + 1..].trim_start();

			let Some(Type_Text) = After.strip_prefix(':') else {
				return Shape::UnknownNamed(S.to_string());
			};

			let Key_Text = Member[1..Bracket_Close].trim();

			if Key_Text.contains(" in ") || Key_Text.starts_with("...") {
				return Shape::UnknownNamed(S.to_string());
			}

			Records.push(Parse_At(Type_Text, Depth + 1));

			continue;
		}

		let Some((Name, Rest)) = Parse_Field_Name(Member) else {
			return Shape::UnknownNamed(S.to_string());
		};

		let Rest = Rest.trim_start();

		let (Optional, Rest) = match Rest.strip_prefix('?') {
			Some(After) => (true, After.trim_start()),

			None => (false, Rest),
		};

		if let Some(Type_Text) = Rest.strip_prefix(':') {
			Fields.push((Name, Parse_At(Type_Text, Depth + 1), Optional));
		} else if Rest.starts_with('(') {
			// Method signature `name(params): Return`.
			let Some(Paren_Close) = Matching_Delimiter(Rest, 0, '(', ')')
			else {
				return Shape::UnknownNamed(S.to_string());
			};

			let After = Rest[Paren_Close + 1..].trim_start();

			let Some(Return_Text) = After.strip_prefix(':') else {
				return Shape::UnknownNamed(S.to_string());
			};

			let Params = Parse_Param_Shapes(&Rest[1..Paren_Close], Depth + 1);

			let Returns = Parse_At(Return_Text, Depth + 1);

			Fields.push((
				Name,
				Shape::Function(Params, Box::new(Returns)),
				Optional,
			));
		} else {
			// Call signatures, construct signatures, spread members and other
			// shapes without a structural model stay permissive.
			return Shape::UnknownNamed(S.to_string());
		}
	}

	if Records.is_empty() {
		Shape::Object(Fields)
	} else {
		let mut Shapes:Vec<Shape> = Vec::new();

		if !Fields.is_empty() {
			Shapes.push(Shape::Object(Fields));
		}

		for Record_Shape in Records {
			Shapes.push(Shape::Record(Box::new(Record_Shape)));
		}

		if Shapes.len() == 1 {
			Shapes.into_iter().next().unwrap_or(Shape::Unknown)
		} else {
			Shape::Intersection(Shapes)
		}
	}
}

/// Parse a field name (identifier or quoted string) and return the remaining
/// text after it.
fn Parse_Field_Name(Member:&str) -> Option<(String, &str)> {
	if Member.starts_with('"') || Member.starts_with('\'') {
		let (Name, End) = Parse_String_Literal(Member)?;

		return Some((Name, &Member[End..]));
	}

	// Numeric property names (`0`, `1.5`, `0x10`).
	if Member
		.as_bytes()
		.first()
		.is_some_and(|Byte| Byte.is_ascii_digit() || *Byte == b'-')
	{
		let mut End = 0usize;

		for (Index, Character) in Member.char_indices() {
			let Numeric = Character.is_ascii_alphanumeric()
				|| matches!(Character, '_' | '.' | '+' | '-');

			if !Numeric {
				break;
			}

			End = Index + Character.len_utf8();
		}

		if End > 0 {
			let Name = &Member[..End];

			if Parse_Number_Literal(Name).is_some() {
				return Some((Name.to_string(), &Member[End..]));
			}
		}

		return None;
	}

	let mut End = 0usize;

	for (Index, Character) in Member.char_indices() {
		if Index == 0 {
			if !Is_Ident_Start(Character) {
				return None;
			}
		} else if !Is_Ident_Continue(Character) {
			break;
		}

		End = Index + Character.len_utf8();
	}

	if End == 0 {
		return None;
	}

	Some((Member[..End].to_string(), &Member[End..]))
}

/// Parse a generic application (`Array<T>`, `Record<K, V>`, `Promise<T>`, ...)
/// or a dotted named reference.
fn Parse_Named(S:&str, Depth:usize) -> Shape {
	let Generic_Open = Top_Level_Positions(S)
		.into_iter()
		.find(|Index| S[*Index..].starts_with('<'));

	if let Some(Open) = Generic_Open {
		let Name = S[..Open].trim();

		if Is_Dotted_Identifier(Name) {
			if let Some(Close) = Matching_Delimiter(S, Open, '<', '>') {
				if S[Close + 1..].trim().is_empty() {
					let Args_Text = &S[Open + 1..Close];

					let Args:Vec<&str> = Split_Top_Level(Args_Text, &[','])
						.into_iter()
						.map(str::trim)
						.filter(|Part| !Part.is_empty())
						.collect();

					match Name {
						"Array" | "ReadonlyArray" if Args.len() == 1 => {
							return Shape::Array(Box::new(Parse_At(
								Args[0],
								Depth + 1,
							)));
						},

						"Promise" if Args.len() == 1 => {
							return Shape::Promise(Box::new(Parse_At(
								Args[0],
								Depth + 1,
							)));
						},

						"Thenable" if Args.len() == 1 => {
							return Shape::Thenable(Box::new(Parse_At(
								Args[0],
								Depth + 1,
							)));
						},

						"Record" if Args.len() == 2 => {
							return Shape::Record(Box::new(Parse_At(
								Args[1],
								Depth + 1,
							)));
						},

						_ => return Shape::UnknownNamed(S.to_string()),
					}
				}
			}
		}

		return Shape::Unknown;
	}

	if Is_Dotted_Identifier(S) {
		return Shape::UnknownNamed(S.to_string());
	}

	Shape::Unknown
}

/// Split a labeled element `name: Type` or `name?: Type` at its top-level
/// colon; returns `(label, optional, type text)`.
fn Split_Label(Part:&str) -> Option<(&str, bool, &str)> {
	let Colon = Find_Top_Level_Colon(Part)?;

	let mut Label = Part[..Colon].trim();

	let Optional = if let Some(Stripped) = Label.strip_suffix('?') {
		Label = Stripped.trim_end();

		true
	} else {
		false
	};

	if !Is_Identifier(Label) {
		return None;
	}

	Some((Label, Optional, Part[Colon + 1..].trim()))
}

/// Find the first `:` at top level.
fn Find_Top_Level_Colon(Text:&str) -> Option<usize> {
	Top_Level_Positions(Text)
		.into_iter()
		.find(|Index| Text[*Index..].starts_with(':'))
}

/// Flatten nested unions produced by parenthesized members.
fn Flatten_Union(Shapes:Vec<Shape>) -> Shape {
	let mut Flat:Vec<Shape> = Vec::new();

	for Item in Shapes {
		match Item {
			Shape::Union(Inner) => Flat.extend(Inner),

			Other => Flat.push(Other),
		}
	}

	if Flat.len() == 1 {
		Flat.into_iter().next().unwrap_or(Shape::Unknown)
	} else {
		Shape::Union(Flat)
	}
}

/// Flatten nested intersections produced by parenthesized members.
fn Flatten_Intersection(Shapes:Vec<Shape>) -> Shape {
	let mut Flat:Vec<Shape> = Vec::new();

	for Item in Shapes {
		match Item {
			Shape::Intersection(Inner) => Flat.extend(Inner),

			Other => Flat.push(Other),
		}
	}

	if Flat.len() == 1 {
		Flat.into_iter().next().unwrap_or(Shape::Unknown)
	} else {
		Shape::Intersection(Flat)
	}
}

/// Strip `Keyword` when it is a whole word followed by whitespace.
fn Strip_Keyword<'a>(Text:&'a str, Keyword:&str) -> Option<&'a str> {
	let Rest = Text.strip_prefix(Keyword)?;

	let First = Rest.chars().next()?;

	if !First.is_whitespace() {
		return None;
	}

	Some(Rest.trim_start())
}

/// Replace comments with spaces, preserving newlines and quoted strings.
fn Strip_Comments(Text:&str) -> String {
	let mut Out = String::with_capacity(Text.len());

	let mut Chars = Text.chars().peekable();

	while let Some(Character) = Chars.next() {
		if Character == '"' || Character == '\'' || Character == '`' {
			Out.push(Character);

			let mut Escaped = false;

			for Next in Chars.by_ref() {
				Out.push(Next);

				if Escaped {
					Escaped = false;

					continue;
				}

				if Next == '\\' {
					Escaped = true;

					continue;
				}

				if Next == Character {
					break;
				}
			}

			continue;
		}

		if Character == '/' {
			match Chars.peek().copied() {
				Some('/') => {
					Chars.next();

					Out.push(' ');

					Out.push(' ');

					while let Some(Next) = Chars.next() {
						if Next == '\n' {
							Out.push('\n');

							break;
						}

						Out.push(' ');
					}

					continue;
				},

				Some('*') => {
					Chars.next();

					Out.push(' ');

					Out.push(' ');

					let mut Prev = '\0';

					while let Some(Next) = Chars.next() {
						if Next == '\n' {
							Out.push('\n');
						} else {
							Out.push(' ');
						}

						if Prev == '*' && Next == '/' {
							break;
						}

						Prev = Next;
					}

					continue;
				},

				_ => {},
			}
		}

		Out.push(Character);
	}

	Out
}

/// Split `Text` at top-level separators, skipping quoted strings and `=>`.
fn Split_Top_Level<'a>(Text:&'a str, Separators:&[char]) -> Vec<&'a str> {
	let mut Parts:Vec<&'a str> = Vec::new();

	let mut Start = 0usize;

	let mut Angle = 0usize;

	let mut Paren = 0usize;

	let mut Brace = 0usize;

	let mut Bracket = 0usize;

	let mut Quote:Option<char> = None;

	let mut Escape = false;

	for (Index, Character) in Text.char_indices() {
		if let Some(Open_Quote) = Quote {
			if Escape {
				Escape = false;
			} else if Character == '\\' {
				Escape = true;
			} else if Character == Open_Quote {
				Quote = None;
			}

			continue;
		}

		match Character {
			'"' | '\'' | '`' => Quote = Some(Character),

			'<' => Angle += 1,

			'>' => {
				let Arrow =
					Text[..Index].trim_end().chars().next_back() == Some('=');

				if !Arrow {
					Angle = Angle.saturating_sub(1);
				}
			},

			'(' => Paren += 1,

			')' => Paren = Paren.saturating_sub(1),

			'{' => Brace += 1,

			'}' => Brace = Brace.saturating_sub(1),

			'[' => Bracket += 1,

			']' => Bracket = Bracket.saturating_sub(1),

			_ if Angle == 0
				&& Paren == 0
				&& Brace == 0
				&& Bracket == 0
				&& Separators.contains(&Character) =>
			{
				Parts.push(&Text[Start..Index]);

				Start = Index + Character.len_utf8();
			},

			_ => {},
		}
	}

	Parts.push(&Text[Start..]);

	Parts
}

/// Byte indices of characters outside quotes and at zero bracket depth.
fn Top_Level_Positions(Text:&str) -> Vec<usize> {
	let mut Positions:Vec<usize> = Vec::new();

	let mut Angle = 0usize;

	let mut Paren = 0usize;

	let mut Brace = 0usize;

	let mut Bracket = 0usize;

	let mut Quote:Option<char> = None;

	let mut Escape = false;

	let Zero = |Angle:usize, Paren:usize, Brace:usize, Bracket:usize| {
		Angle == 0 && Paren == 0 && Brace == 0 && Bracket == 0
	};

	for (Index, Character) in Text.char_indices() {
		if let Some(Open_Quote) = Quote {
			if Escape {
				Escape = false;
			} else if Character == '\\' {
				Escape = true;
			} else if Character == Open_Quote {
				Quote = None;
			}

			continue;
		}

		match Character {
			'"' | '\'' | '`' => {
				if Zero(Angle, Paren, Brace, Bracket) {
					Positions.push(Index);
				}

				Quote = Some(Character);
			},

			'<' => {
				if Zero(Angle, Paren, Brace, Bracket) {
					Positions.push(Index);
				}

				Angle += 1;
			},

			'>' => {
				let Arrow =
					Text[..Index].trim_end().chars().next_back() == Some('=');

				if Arrow {
					if Zero(Angle, Paren, Brace, Bracket) {
						Positions.push(Index);
					}
				} else {
					Angle = Angle.saturating_sub(1);
				}
			},

			'(' => {
				if Zero(Angle, Paren, Brace, Bracket) {
					Positions.push(Index);
				}

				Paren += 1;
			},

			')' => Paren = Paren.saturating_sub(1),

			'{' => {
				if Zero(Angle, Paren, Brace, Bracket) {
					Positions.push(Index);
				}

				Brace += 1;
			},

			'}' => Brace = Brace.saturating_sub(1),

			'[' => {
				if Zero(Angle, Paren, Brace, Bracket) {
					Positions.push(Index);
				}

				Bracket += 1;
			},

			']' => Bracket = Bracket.saturating_sub(1),

			_ => {
				if Zero(Angle, Paren, Brace, Bracket) {
					Positions.push(Index);
				}
			},
		}
	}

	Positions
}

/// Split object members at top-level `;`, `,` or newline; a newline that
/// continues a union/intersection or arrow is not a separator.
fn Split_Members(Text:&str) -> Vec<&str> {
	let mut Parts:Vec<&str> = Vec::new();

	let mut Start = 0usize;

	let mut Angle = 0usize;

	let mut Paren = 0usize;

	let mut Brace = 0usize;

	let mut Bracket = 0usize;

	let mut Quote:Option<char> = None;

	let mut Escape = false;

	for (Index, Character) in Text.char_indices() {
		if let Some(Open_Quote) = Quote {
			if Escape {
				Escape = false;
			} else if Character == '\\' {
				Escape = true;
			} else if Character == Open_Quote {
				Quote = None;
			}

			continue;
		}

		match Character {
			'"' | '\'' | '`' => Quote = Some(Character),

			'<' => Angle += 1,

			'>' => {
				let Arrow =
					Text[..Index].trim_end().chars().next_back() == Some('=');

				if !Arrow {
					Angle = Angle.saturating_sub(1);
				}
			},

			'(' => Paren += 1,

			')' => Paren = Paren.saturating_sub(1),

			'{' => Brace += 1,

			'}' => Brace = Brace.saturating_sub(1),

			'[' => Bracket += 1,

			']' => Bracket = Bracket.saturating_sub(1),

			';' | ','
				if Angle == 0 && Paren == 0 && Brace == 0 && Bracket == 0 =>
			{
				Parts.push(&Text[Start..Index]);

				Start = Index + 1;
			},

			'\n' | '\r'
				if Angle == 0 && Paren == 0 && Brace == 0 && Bracket == 0 =>
			{
				let Prev = Text[..Index].trim_end().chars().next_back();

				let Next = Text[Index + Character.len_utf8()..]
					.trim_start()
					.chars()
					.next();

				let Continuation =
					matches!(Prev, Some('|' | '&' | ':' | '=' | '>'))
						|| matches!(Next, Some('|' | '&'));

				if !Continuation {
					Parts.push(&Text[Start..Index]);

					Start = Index + Character.len_utf8();
				}
			},

			_ => {},
		}
	}

	Parts.push(&Text[Start..]);

	Parts
}

/// Find the delimiter matching the opener at `Open_Index`.
fn Matching_Delimiter(
	Text:&str,

	Open_Index:usize,

	Open:char,

	Close:char,
) -> Option<usize> {
	let mut Depth = 0usize;

	let mut Quote:Option<char> = None;

	let mut Escape = false;

	for (Offset, Character) in Text[Open_Index..].char_indices() {
		let Index = Open_Index + Offset;

		if let Some(Open_Quote) = Quote {
			if Escape {
				Escape = false;
			} else if Character == '\\' {
				Escape = true;
			} else if Character == Open_Quote {
				Quote = None;
			}

			continue;
		}

		if Character == '"' || Character == '\'' || Character == '`' {
			Quote = Some(Character);

			continue;
		}

		if Character == Open {
			Depth += 1;

			continue;
		}

		if Character == Close {
			// The `>` of an arrow `=>` closes no angle bracket.
			if Close == '>'
				&& Text[..Index].trim_end().chars().next_back() == Some('=')
			{
				continue;
			}

			Depth = Depth.saturating_sub(1);

			if Depth == 0 {
				return Some(Index);
			}
		}
	}

	None
}

/// Parse a quoted string literal; returns the unescaped value and the byte
/// offset just after the closing quote.
fn Parse_String_Literal(S:&str) -> Option<(String, usize)> {
	let Quote = S.chars().next()?;

	if Quote != '"' && Quote != '\'' && Quote != '`' {
		return None;
	}

	let mut Value = String::new();

	let mut Index = Quote.len_utf8();

	while Index < S.len() {
		let Character = S[Index..].chars().next()?;

		if Character == '\\' {
			Index += 1;

			if Index >= S.len() {
				return None;
			}

			let Escaped = S[Index..].chars().next()?;

			Index += Escaped.len_utf8();

			match Escaped {
				'n' => Value.push('\n'),

				'r' => Value.push('\r'),

				't' => Value.push('\t'),

				'0' => Value.push('\0'),

				'b' => Value.push('\u{0008}'),

				'f' => Value.push('\u{000C}'),

				'v' => Value.push('\u{000B}'),

				'\\' => Value.push('\\'),

				'\'' => Value.push('\''),

				'"' => Value.push('"'),

				'`' => Value.push('`'),

				'x' => {
					let (Code, Next) = Decode_Hex(S, Index, 2)?;

					Index = Next;

					Value.push(char::from_u32(Code)?);
				},

				'u' => {
					if S[Index..].starts_with('{') {
						let Close = S[Index + 1..].find('}')? + Index + 1;

						let Digits = &S[Index + 1..Close];

						if Digits.is_empty() || Digits.len() > 6 {
							return None;
						}

						let (Code, _) = Decode_Hex(Digits, 0, Digits.len())?;

						Value.push(char::from_u32(Code)?);

						Index = Close + 1;
					} else {
						let (First, After_First) = Decode_Hex(S, Index, 4)?;

						Index = After_First;

						if (0xD800..=0xDBFF).contains(&First) {
							if !S[Index..].starts_with("\\u") {
								return None;
							}

							let (Second, After_Second) =
								Decode_Hex(S, Index + 2, 4)?;

							if !(0xDC00..=0xDFFF).contains(&Second) {
								return None;
							}

							Index = After_Second;

							let Combined = 0x10000
								+ ((First - 0xD800) << 10)
								+ (Second - 0xDC00);

							Value.push(char::from_u32(Combined)?);
						} else {
							Value.push(char::from_u32(First)?);
						}
					}
				},

				Other => Value.push(Other),
			}

			continue;
		}

		Index += Character.len_utf8();

		if Character == Quote {
			return Some((Value, Index));
		}

		Value.push(Character);
	}

	None
}

/// Decode exactly `Count` hexadecimal digits starting at `Start`.
fn Decode_Hex(Text:&str, Start:usize, Count:usize) -> Option<(u32, usize)> {
	let Bytes = Text.as_bytes();

	let End = Start.checked_add(Count)?;

	let Slice = Bytes.get(Start..End)?;

	let mut Value = 0u32;

	for &Byte in Slice {
		let Digit = match Byte {
			b'0'..=b'9' => u32::from(Byte - b'0'),

			b'a'..=b'f' => u32::from(Byte - b'a') + 10,

			b'A'..=b'F' => u32::from(Byte - b'A') + 10,

			_ => return None,
		};

		Value = Value * 16 + Digit;
	}

	Some((Value, End))
}

/// Whether `S` is exactly a numeric literal (decimal, hex, binary or octal,
/// with optional `_` separators between digits). BigInt literals with a
/// trailing `n` are intentionally not numeric literal shapes; they fall
/// through to `Unknown`.
fn Is_Number_Literal(S:&str) -> bool { Parse_Number_Literal(S).is_some() }

/// Parse one numeric literal type text into its numeric value.
pub(super) fn Parse_Number_Literal(Text:&str) -> Option<f64> {
	let Text = Text.trim();

	if Text.is_empty() {
		return None;
	}

	let (Sign, Body) = match Text.as_bytes()[0] {
		b'-' => (-1.0f64, &Text[1..]),

		b'+' => (1.0f64, &Text[1..]),

		_ => (1.0f64, Text),
	};

	if Body.is_empty() {
		return None;
	}

	if let Some(Digits) =
		Body.strip_prefix("0x").or_else(|| Body.strip_prefix("0X"))
	{
		return Parse_Radix_Literal(Sign, Digits, 16);
	}

	if let Some(Digits) =
		Body.strip_prefix("0b").or_else(|| Body.strip_prefix("0B"))
	{
		return Parse_Radix_Literal(Sign, Digits, 2);
	}

	if let Some(Digits) =
		Body.strip_prefix("0o").or_else(|| Body.strip_prefix("0O"))
	{
		return Parse_Radix_Literal(Sign, Digits, 8);
	}

	if !Underscores_Between(Body, |Byte| Byte.is_ascii_digit()) {
		return None;
	}

	let Clean:String =
		Body.chars().filter(|Character| *Character != '_').collect();

	if !Is_Decimal_Literal(&Clean) {
		return None;
	}

	Clean.parse::<f64>().ok().map(|Value| Sign * Value)
}

/// Parse the digits of a `0x`/`0b`/`0o` literal into a floating value.
fn Parse_Radix_Literal(Sign:f64, Digits:&str, Radix:u32) -> Option<f64> {
	if Digits.is_empty() {
		return None;
	}

	if !Underscores_Between(Digits, |Byte| char::from(Byte).is_digit(Radix)) {
		return None;
	}

	let mut Value = 0.0f64;

	let mut Any = false;

	for Character in Digits.chars() {
		if Character == '_' {
			continue;
		}

		let Digit = Character.to_digit(Radix)?;

		Value = Value * f64::from(Radix) + f64::from(Digit);

		Any = true;
	}

	if !Any {
		return None;
	}

	Some(Sign * Value)
}

/// Whether every `_` in `Text` sits between two bytes accepted by `Is_Digit`;
/// leading, trailing and repeated separators are rejected.
fn Underscores_Between(Text:&str, Is_Digit:impl Fn(u8) -> bool) -> bool {
	let Bytes = Text.as_bytes();

	if Bytes.first() == Some(&b'_') || Bytes.last() == Some(&b'_') {
		return false;
	}

	for (Index, Byte) in Bytes.iter().enumerate() {
		if *Byte != b'_' {
			continue;
		}

		let Previous = Index.checked_sub(1).and_then(|At| Bytes.get(At));

		let Next = Bytes.get(Index + 1);

		if !Previous.is_some_and(|Byte| Is_Digit(*Byte))
			|| !Next.is_some_and(|Byte| Is_Digit(*Byte))
		{
			return false;
		}
	}

	true
}

/// Whether `S` is exactly a decimal numeric literal without separators.
fn Is_Decimal_Literal(S:&str) -> bool {
	let Bytes = S.as_bytes();

	if Bytes.is_empty() {
		return false;
	}

	let mut Index = 0usize;

	if Bytes[Index] == b'-' || Bytes[Index] == b'+' {
		Index += 1;
	}

	let Integer_Start = Index;

	while Index < Bytes.len() && Bytes[Index].is_ascii_digit() {
		Index += 1;
	}

	if Index == Integer_Start {
		return false;
	}

	if Index < Bytes.len() && Bytes[Index] == b'.' {
		Index += 1;

		let Fraction_Start = Index;

		while Index < Bytes.len() && Bytes[Index].is_ascii_digit() {
			Index += 1;
		}

		if Index == Fraction_Start {
			return false;
		}
	}

	if Index < Bytes.len() && (Bytes[Index] == b'e' || Bytes[Index] == b'E') {
		Index += 1;

		if Index < Bytes.len() && (Bytes[Index] == b'+' || Bytes[Index] == b'-')
		{
			Index += 1;
		}

		let Exponent_Start = Index;

		while Index < Bytes.len() && Bytes[Index].is_ascii_digit() {
			Index += 1;
		}

		if Index == Exponent_Start {
			return false;
		}
	}

	Index == Bytes.len()
}

/// Whether `Character` can start an identifier.
fn Is_Ident_Start(Character:char) -> bool {
	Character.is_ascii_alphabetic() || Character == '_' || Character == '$'
}

/// Whether `Character` can continue an identifier.
fn Is_Ident_Continue(Character:char) -> bool {
	Character.is_ascii_alphanumeric() || Character == '_' || Character == '$'
}

/// Whether `Text` is one identifier.
pub(super) fn Is_Identifier(Text:&str) -> bool {
	let mut Chars = Text.chars();

	let Some(First) = Chars.next() else {
		return false;
	};

	if !Is_Ident_Start(First) {
		return false;
	}

	Chars.all(Is_Ident_Continue)
}

/// Whether `Text` is dot-separated identifiers (`Foo`, `Foo.Bar`).
fn Is_Dotted_Identifier(Text:&str) -> bool {
	!Text.is_empty() && Text.split('.').all(Is_Identifier)
}
