//! # Style::Blank::TypeScript::Read: read one line's OXC projection
//!
//! ## Contract
//!
//! - `Fn(Source, Lines, Starts, Parsed) -> Vec<Info::TypeScriptInfo>` MUST read
//!   every line's delimiters, string/comment spans and fences from OXC.
//!
//! ## Limits
//!
//! - Reads only the tokens, comments and statements OXC supplies.

/// Read every line's delimiters, string/comment spans and fences from OXC.
pub(super) fn Fn(
	Source: &str,

	Lines: &[&str],

	Starts: &[usize],

	Parsed: &ParserReturn<'_>,
) -> Vec<super::Info::TypeScriptInfo> {
	let mut Info: Vec<super::Info::TypeScriptInfo> =
		vec![super::Info::TypeScriptInfo::default(); Lines.len()];

	for Token in &Parsed.tokens {
		let Start = Token.start() as usize;

		let End = Token.end() as usize;

		if End <= Start {
			continue;
		}

		let Line = super::Line_Of::Fn(Starts, Start);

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

		let EndLine = super::Line_Of::Fn(Starts, End - 1);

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

		let StartLine = super::Line_Of::Fn(Starts, Start);

		let EndLine = super::Line_Of::Fn(Starts, End - 1);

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

		let mut First: Option<usize> = None;

		let mut Last: Option<usize> = None;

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
			let Covered = |At: usize| {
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

		if !Source.get(Start..End).unwrap_or("").contains('{') {
			continue;
		}

		let StartLine = super::Line_Of::Fn(Starts, Start);

		let EndLine = super::Line_Of::Fn(Starts, End - 1);

		for Each in StartLine..EndLine {
			if Each >= Info.len() {
				break;
			}

			Info[Each].InImport = true;
		}
	}

	Info
}

use Syntactic::TypeScript::Oxc::{
	Ast::ast::{CommentKind, Statement},
	Parser::{Kind, ParserReturn},
};
