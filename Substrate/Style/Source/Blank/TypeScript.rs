//! # Style::Blank::TypeScript: the blank-line rule for TypeScript source
//!
//! ## Contract
//!
//! - `Transform(Source:&str) -> String`: the source with a blank line after
//!   every boundary that earns one.
//! - `MUST` scan single-quoted, double-quoted and template literals, and track
//!   `${...}` interpolation depth, so a delimiter inside a literal never moves
//!   a depth (mechanism: `Read`, `Mid`).
//! - `MUST` fence `import`/`export { ... }` blocks and comment lines so neither
//!   earns a blank line (mechanism: `Import`, `Comment`).
//!
//! ## Limits
//!
//! - Does not track a regex literal, so a brace inside one can move a depth.
//! - Does not remove an existing blank line.
//! - Applies to `.ts`, `.tsx`, `.js` and `.jsx`; callers own the extension
//!   decision.
//!
//! Implementation detail: `OpenBraceMaxDepth`, `Mid`, `Read`, `Import` and
//! `Comment` are the module's own, used only by `Transform`.

use crate::Blank::{Insert, Scan, State, Step};

/// The brace depth at which a `{` still earns a blank line.
///
/// One covers `class`, `function`, `interface`, `enum` and `namespace`;
/// the `if`, `for` and arrow bodies inside one are left alone.
const OpenBraceMaxDepth:usize = 1;

/// The source with a blank line after every boundary that earns one.
pub fn Transform(Source:&str) -> String {

	let Lines:Vec<&str> = Source.split('\n').collect();

	let mut Out:Vec<&str> = Vec::with_capacity(Lines.len() * 2);

	let mut State = State::default();

	let mut Mid = Mid::default();

	for (Index, Line) in Lines.iter().enumerate() {
		let (Scanned, Next) = Read(Line, Mid);

		Mid = Next;

		State.Block = Scanned.Block;

		if !State.Block && !Scanned.String {
			Import::Step(&mut State, Line);

			Step(&mut State, &Scanned);
		}

		Out.push(Line);

		if (State.Block || Comment::Line(Line))

			|| State.InImport
			|| Scanned.String
		{
			continue;
		}

		if Line.trim_end().is_empty() {
			continue;
		}

		if Index + 1 >= Lines.len() {
			continue;
		}

		if Insert(&State, Scanned.Last, Lines[Index + 1], OpenBraceMaxDepth) {
			Out.push("");
		}
	}

	Out.join("\n")
}

/// The string and comment state a line leaves open.
#[derive(Debug, Clone, Copy, Default)]
struct Mid {

	/// Whether the line starts or ends inside a `/* */` comment.
	Block:bool,

	/// Whether the line starts or ends inside a single-quoted string.
	Single:bool,

	/// Whether the line starts or ends inside a double-quoted string.
	Double:bool,

	/// Whether the line starts or ends inside a template literal's text.
	Template:bool,
}

/// Read one TypeScript line, reporting only the delimiters that are code.
fn Read(Line:&str, Mid:Mid) -> (Scan, Mid) {

	let Chars:Vec<char> = Line.chars().collect();

	let Length = Chars.len();

	let mut Scanned = Scan { Block:Mid.Block, ..Default::default() };

	let mut Position = 0usize;

	let mut InBlock = Mid.Block;

	let mut InSingle = Mid.Single;

	let mut InDouble = Mid.Double;

	let mut InTemplateText = Mid.Template;

	let mut InTemplateExpr = 0i64;

	while Position < Length {
		let Character = Chars[Position];

		if InDouble {
			if Character == '\\' {
				Position += 2;

				continue;
			}

			if Character == '"' {
				InDouble = false;
			}

			Position += 1;

			continue;
		}

		if InSingle {
			if Character == '\\' {
				Position += 2;

				continue;
			}

			if Character == '\'' {
				InSingle = false;
			}

			Position += 1;

			continue;
		}

		if InTemplateText && InTemplateExpr == 0 {
			if Character == '`' {
				InTemplateText = false;

				Position += 1;

				continue;
			}

			if Character == '$'
				&& Position + 1 < Length
				&& Chars[Position + 1] == '{'
			{
				InTemplateExpr = 1;

				Position += 2;

				continue;
			}

			Position += 1;

			continue;
		}

		if InTemplateExpr > 0 {
			if Character == '\\' {
				Position += 2;

				continue;
			}

			if Character == '"' {
				InDouble = !InDouble;

				Position += 1;

				continue;
			}

			if Character == '\'' {
				InSingle = !InSingle;

				Position += 1;

				continue;
			}

			if Character == '`' {
				InTemplateText = true;

				Position += 1;

				continue;
			}

			if Character == '{' {
				InTemplateExpr += 1;

				Scanned.Brace += 1;

				Scanned.Last = Some(Character);

				Position += 1;

				continue;
			}

			if Character == '}' {
				InTemplateExpr -= 1;

				if InTemplateExpr == 0 {
					InTemplateText = true;

					Position += 1;

					continue;
				}

				Scanned.Brace -= 1;

				Scanned.Last = Some(Character);

				Position += 1;

				continue;
			}

			match Character {
				'(' => Scanned.Paren += 1,

				')' => Scanned.Paren -= 1,

				_ => {},
			}

			if !Character.is_whitespace() {
				Scanned.Last = Some(Character);
			}

			Position += 1;

			continue;
		}

		if InBlock {
			if Character == '*'
				&& Position + 1 < Length
				&& Chars[Position + 1] == '/'
			{
				InBlock = false;

				Position += 2;

				continue;
			}

			Position += 1;

			continue;
		}

		if Character == '`' {
			InTemplateText = !InTemplateText;

			Position += 1;

			continue;
		}

		if Character == '"' {
			InDouble = true;

			Position += 1;

			continue;
		}

		if Character == '\'' {
			InSingle = true;

			Position += 1;

			continue;
		}

		if Character == '/' && Position + 1 < Length {
			match Chars[Position + 1] {
				'/' => break,

				'*' => {
					InBlock = true;

					Position += 2;

					continue;
				},

				_ => {},
			}
		}

		match Character {
			'(' => Scanned.Paren += 1,

			')' => Scanned.Paren -= 1,

			'{' => Scanned.Brace += 1,

			'}' => Scanned.Brace -= 1,

			_ => {},
		}

		if !Character.is_whitespace() {
			Scanned.Last = Some(Character);
		}

		Position += 1;
	}

	Scanned.Block = InBlock;

	Scanned.String = InDouble || InSingle || InTemplateText;

	(
		Scanned,

		Mid {
			Block:InBlock,
			Double:InDouble,
			Single:InSingle,
			Template:InTemplateText,
		},
	)
}

/// The `import`/`export` fence: a `{ ... }` block is one statement.
mod Import {
	use crate::Blank::State;

	/// Track whether `Line` is inside an `import`/`export` block.
	pub fn Step(State:&mut State, Line:&str) {
		if Open(Line) {
			State.InImport = true;
		}

		if State.InImport {
			State.Import += Count(Line, '{') - Count(Line, '}');

			if State.Import <= 0 {
				State.InImport = false;

				State.Import = 0;
			}
		}
	}

	/// Whether `Line` opens an `import`/`export` block.
	fn Open(Line:&str) -> bool {
		let Trimmed = Line.trim_start();

		let Rest = match Trimmed.strip_prefix("import") {
			Some(Rest) => Rest,

			None => {
				match Trimmed.strip_prefix("export") {
					Some(Rest) => Rest,

					None => return false,
				}
			},
		};

		let Rest = Rest.trim_start();

		if Rest.starts_with('{') {
			return true;
		}

		let Rest = match Rest.strip_prefix("type") {
			Some(Rest) => Rest.trim_start(),

			None => return false,
		};

		Rest.starts_with('{')
	}

	/// How many times `Character` occurs in `Line`.
	fn Count(Line:&str, Character:char) -> i64 {
		Line.matches(Character).count() as i64
	}
}

/// The comment fence: a comment line is not a statement.
mod Comment {
	/// Whether `Line` is a comment or a comment continuation.
	pub fn Line(Line:&str) -> bool {
		let Trimmed = Line.trim_start();

		Trimmed.starts_with("//") || Trimmed.starts_with('*')
	}
}
