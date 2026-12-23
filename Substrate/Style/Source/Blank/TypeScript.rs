//! # Style::Blank::TypeScript: the blank-line rule for TypeScript source
//!
//! ## Contract
//!
//! - `Transform(Source:&str) -> String`: the source with a blank line after
//!   every boundary that earns one.
//! - `MUST` read code delimiters, string/template/comment spans and statement
//!   boundaries from OXC (`oxc_parser` tokens and program, `oxc_ast` statement
//!   and comment nodes, `oxc_span` spans), never from a hand character scanner
//!   (mechanism: `Parse`, `Read`, `Info`).
//! - `MUST` fence `import`/`export { ... }` declaration blocks and comment-only
//!   lines so neither earns a blank line (mechanism: the AST `Statement` spans
//!   and `Program.comments` collected in `Read`).
//! - `MUST` keep the line rule itself in `Style::Blank` (`State`, `Scan`,
//!   `Step`, `Insert`); this module only reports what one line did.
//!
//! ## Limits
//!
//! - Does not remove an existing blank line.
//! - Applies to `.ts`, `.tsx`, `.js` and `.jsx`; callers own the extension
//!   decision. The text is parsed as TypeScript, then as TSX when TypeScript
//!   reports a diagnostic; formatting never refuses a file.
//! - A text for which OXC produces no token stream (a fatal parse) is returned
//!   unchanged rather than scanned by hand.
//! - Template interpolation braces are part of the OXC template token, not
//!   separate `{`/`}` tokens, so a template expression does not move the brace
//!   depth.
//!
//! Implementation detail: `Info` is the per-line projection of the OXC parse
//! used only by `Transform`; `Read` fills it.

use oxc_allocator::Allocator;
use oxc_ast::ast::{CommentKind, Statement};
use oxc_parser::{Kind, ParserReturn};
use oxc_span::SourceType;

use crate::Blank::{Insert, Scan, State, Step};

/// The brace depth at which a `{` still earns a blank line.
///
/// One covers `class`, `function`, `interface`, `enum` and `namespace`;
/// the `if`, `for` and arrow bodies inside one are left alone.
const OpenBraceMaxDepth:usize = 1;

/// What one line did, as read from the OXC parse.
#[derive(Debug, Clone, Default)]
struct Info {
	/// How many parentheses the line opened, less how many it closed.
	Paren:i64,

	/// How many braces the line opened, less how many it closed.
	Brace:i64,

	/// The last code character on the line, or none for a blank line.
	Last:Option<char>,

	/// Whether the line ends inside a `/* */` comment.
	Block:bool,

	/// Whether the line ends inside a string or template literal token.
	String:bool,

	/// Whether the line is a comment line or starts inside a block comment.
	Comment:bool,

	/// Whether the line is inside a multiline `import`/`export { ... }` block.
	InImport:bool,
}

/// The source with a blank line after every boundary that earns one.
pub fn Transform(Source:&str) -> String {
	let Lines:Vec<&str> = Source.split('\n').collect();

	let Starts = Starts(&Lines);

	let Info = {
		let Allocator = Allocator::default();

		let First = Syntactic::TypeScript::Parse::Tokens(
			&Allocator,
			Source,
			SourceType::ts(),
		);

		if !First.diagnostics.has_errors() {
			Read(Source, &Lines, &Starts, &First)
		} else {
			let Allocator = Allocator::default();

			let Second = Syntactic::TypeScript::Parse::Tokens(
				&Allocator,
				Source,
				SourceType::tsx(),
			);

			Read(Source, &Lines, &Starts, &Second)
		}
	};

	let mut Out:Vec<&str> = Vec::with_capacity(Lines.len() * 2);

	let mut State = State::default();

	for (Index, Line) in Lines.iter().enumerate() {
		let One = &Info[Index];

		State.Block = One.Block;

		if !State.Block && !One.String {
			Step(
				&mut State,
				&Scan {
					Paren:One.Paren,

					Brace:One.Brace,

					Last:One.Last,

					Block:One.Block,

					String:One.String,
				},
			);
		}

		Out.push(Line);

		if State.Block || One.Comment || One.InImport || One.String {
			continue;
		}

		if Line.trim_end().is_empty() {
			continue;
		}

		if Index + 1 >= Lines.len() {
			continue;
		}

		if Insert(&State, One.Last, Lines[Index + 1], OpenBraceMaxDepth) {
			Out.push("");
		}
	}

	Out.join("\n")
}

/// The byte offset each line starts at.
fn Starts(Lines:&[&str]) -> Vec<usize> {
	let mut Starts = Vec::with_capacity(Lines.len());

	let mut Offset = 0usize;

	for Line in Lines {
		Starts.push(Offset);

		Offset += Line.len() + 1;
	}

	Starts
}

/// The line a byte offset belongs to.
fn Line_Of(Starts:&[usize], At:usize) -> usize {
	match Starts.partition_point(|Each| *Each <= At) {
		0 => 0,

		Index => Index - 1,
	}
}

/// Read every line's delimiters, string/comment spans and fences from OXC.
fn Read(
	Source:&str,

	Lines:&[&str],

	Starts:&[usize],

	Parsed:&ParserReturn<'_>,
) -> Vec<Info> {
	let mut Info:Vec<Info> = vec![Info::default(); Lines.len()];

	for Token in &Parsed.tokens {
		let Start = Token.start() as usize;

		let End = Token.end() as usize;

		if End <= Start {
			continue;
		}

		let Line = Line_Of(Starts, Start);

		if Line >= Info.len() {
			continue;
		}

		match Token.kind() {
			Kind::LParen => Info[Line].Paren += 1,

			Kind::RParen => Info[Line].Paren -= 1,

			Kind::LCurly => Info[Line].Brace += 1,

			Kind::RCurly => Info[Line].Brace -= 1,

			_ => {},
		}

		match Token.kind() {
			Kind::Str
			| Kind::NoSubstitutionTemplate
			| Kind::TemplateHead
			| Kind::TemplateMiddle
			| Kind::TemplateTail => {},

			_ => {
				let Byte = Source.as_bytes()[End - 1];

				Info[Line].Last = match Byte {
					128.. => None,

					_ => Some(Byte as char),
				};
			},
		}

		let EndLine = Line_Of(Starts, End - 1);

		for Each in Line..=EndLine {
			if Each >= Info.len() {
				break;
			}

			let LineEnd = Starts[Each] + Lines[Each].len();

			if Start <= LineEnd && End > LineEnd {
				Info[Each].String = true;
			}
		}
	}

	for Comment in &Parsed.program.comments {
		let Start = Comment.span.start as usize;

		let End = Comment.span.end as usize;

		if End <= Start {
			continue;
		}

		let StartLine = Line_Of(Starts, Start);

		let EndLine = Line_Of(Starts, End - 1);

		let Block = matches!(
			Comment.kind,
			CommentKind::SingleLineBlock | CommentKind::MultiLineBlock
		);

		for Each in StartLine..=EndLine {
			if Each >= Info.len() {
				break;
			}

			let LineStart = Starts[Each];

			let LineEnd = LineStart + Lines[Each].len();

			if Block && Start <= LineEnd && End > LineEnd {
				Info[Each].Block = true;
			}

			if Block && Start < LineStart && End > LineStart {
				Info[Each].Comment = true;
			}
		}
	}

	for (Index, Line) in Lines.iter().enumerate() {
		let LineStart = Starts[Index];

		let mut First:Option<usize> = None;

		let mut Last:Option<usize> = None;

		for (Offset, Character) in Line.char_indices() {
			if Character.is_whitespace() {
				continue;
			}

			let At = LineStart + Offset;

			if First.is_none() {
				First = Some(At);
			}

			Last = Some(At);
		}

		if let (Some(First), Some(Last)) = (First, Last) {
			let Covered = |At:usize| {
				Parsed.program.comments.iter().any(|Each| {
					(Each.span.start as usize) <= At
						&& At < (Each.span.end as usize)
				})
			};

			if Covered(First) && Covered(Last) {
				Info[Index].Comment = true;
			}
		}
	}

	for Statement in &Parsed.program.body {
		let Span = match Statement {
			Statement::ImportDeclaration(One) => One.span,

			Statement::ExportNamedDeclaration(One) => One.span,

			Statement::ExportFromDeclaration(One) => One.span,

			_ => continue,
		};

		let Start = Span.start as usize;

		let End = Span.end as usize;

		if End <= Start {
			continue;
		}

		let Text = Source.get(Start..End).unwrap_or("");

		if !Text.contains('{') {
			continue;
		}

		let StartLine = Line_Of(Starts, Start);

		let EndLine = Line_Of(Starts, End - 1);

		for Each in StartLine..EndLine {
			if Each >= Info.len() {
				break;
			}

			Info[Each].InImport = true;
		}
	}

	Info
}

#[cfg(test)]
mod Tests {
	use super::*;

	/// A top-level statement ending in `;` earns a blank line before the next.
	#[test]
	fn separates_statements() {
		assert_eq!(
			Transform("const A = 1;\nconst B = 2;\n"),
			"const A = 1;\n\nconst B = 2;\n"
		);
	}

	/// A multiline `import { ... }` block is one statement: only the closing
	/// line earns a blank line.
	#[test]
	fn fences_import_block() {
		let Source = "import {\n\tA,\n\tB\n} from \"./x\";\nconst C = 1;\n";

		assert_eq!(
			Transform(Source),
			"import {\n\tA,\n\tB\n} from \"./x\";\n\nconst C = 1;\n"
		);
	}

	/// A comment line is not a statement and earns no blank line.
	#[test]
	fn skips_comment_line() {
		let Source = "// note\nconst A = 1;\n";

		assert_eq!(Transform(Source), Source);
	}

	/// A delimiter inside a string literal does not move the brace depth.
	#[test]
	fn ignores_string_delimiters() {
		let Source = "const A = \"}\";\nconst B = 2;\n";

		assert_eq!(Transform(Source), "const A = \"}\";\n\nconst B = 2;\n");
	}
}
