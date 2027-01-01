//! # Style::Blank::TypeScript::Transform: the blank-line rule for TypeScript
//!
//! ## Contract
//!
//! - `Fn(Source:&str) -> String` MUST return the source with a blank line after
//!   every boundary that earns one.
//! - `MUST` read code delimiters, string/template/comment spans and statement
//!   boundaries from OXC (`oxc_parser` tokens and program, `oxc_ast` statement
//!   and comment nodes, `oxc_span` spans), never from a hand character scanner
//!   (mechanism: `Parse`, `Read`, `Info`).
//! - `MUST` fence `import`/`export { ... }` declaration blocks and comment-only
//!   lines so neither earns a blank line.
//! - `MUST` keep the line rule itself in `Style::Blank` (`State::BlankStateRow`,
//!   `Scan::BlankScan`, `Step::Fn`, `Insert::Fn`).
//!
//! ## Limits
//!
//! - Does not remove an existing blank line.
//! - The text is parsed as TypeScript, then as TSX when TypeScript reports a
//!   diagnostic; formatting never refuses a file.

/// The source with a blank line after every boundary that earns one.
pub fn Fn(Source:&str) -> String {

	let Lines:Vec<&str> = Source.split('\n').collect();

	let Starts = super::Starts::Fn(&Lines);

	let Info = {
		let Allocator = Allocator::default();

		let First = Syntactic::TypeScript::Parse::Tokens::Fn(
			&Allocator,

			Source,

			SourceType::ts(),
		);

		if !First.diagnostics.has_errors() {
			super::Read::Fn(Source, &Lines, &Starts, &First)
		} else {
			let Allocator = Allocator::default();

			let Second = Syntactic::TypeScript::Parse::Tokens::Fn(
				&Allocator,

				Source,

				SourceType::tsx(),
			);

			super::Read::Fn(Source, &Lines, &Starts, &Second)
		}
	};

	let mut Out:Vec<&str> = Vec::with_capacity(Lines.len() * 2);

	let mut State = super::super::State::BlankStateRow::default();

	for (Index, Line) in Lines.iter().enumerate() {
		let One = &Info[Index];

		State.Block = One.Block;

		if !State.Block && !One.String {
			super::super::Step::Fn(
				&mut State,

				&super::super::Scan::BlankScan {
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

		if super::super::Insert::Fn(
			&State,

			One.Last,

			Lines[Index + 1],

			super::OpenBraceMaxDepth::Const,
		) {
			Out.push("");
		}
	}

	Out.join("\n")
}

use Syntactic::TypeScript::Oxc::{Allocator, SourceType};
