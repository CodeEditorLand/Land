//! # Eliminate::Stage::TypeScript::Support::Export::Remove: the byte range of the inlined declaration
//!
//! ## Contract
//!
//! - `Fn(Source:&str, VarDecl:&VariableDeclaration, Decl:&VariableDeclarator) -> Option<(usize, usize)>`:
//!   the byte range to delete: for the only declarator, the declaration line
//!   when a leading comment block sits directly above it (leaving the following
//!   blank line in place so the comment block keeps its separation from the
//!   export), otherwise the shared `Edit::LineRange` line removal; for a
//!   multi-declarator statement, the shared `Edit::DeclaratorRange` removal of
//!   the one declarator and its comma.
//!
//! ## Limits
//!
//! - A declaration sharing its line with another statement deletes only the
//!   statement bytes, leaving the line's other code and comments intact.

/// The byte range to remove for one inlined default-export declaration.
pub(in crate::Stage::TypeScript) fn Fn(
	Source: &str,

	VarDecl: &VariableDeclaration<'_>,

	Decl: &VariableDeclarator<'_>,
) -> Option<(usize, usize)> {
	match VarDecl.declarations.len() == 1 {
		true => {
			match crate::Stage::TypeScript::Support::Edit::Leading::Fn(
				Source,
				VarDecl.span.start as usize,
			) {
				Some(_) => Some(KeepBlank(
					Source,
					VarDecl.span.start as usize,
					VarDecl.span.end as usize,
				)),

				None => Some(
					crate::Stage::TypeScript::Support::Edit::LineRange::Fn(
						Source,
						VarDecl.span,
					),
				),
			}
		},

		false => {
			crate::Stage::TypeScript::Support::Edit::DeclaratorRange::Fn(
				Source,
				Decl.span,
			)
		},
	}
}

/// The byte range of one statement line, deleting only the line and keeping a
/// following blank line.
fn KeepBlank(Source: &str, Start: usize, End: usize) -> (usize, usize) {
	let Bytes = Source.as_bytes();

	let mut LineStart = Start;

	while LineStart > 0 && Bytes[LineStart - 1] != b'\n' {
		LineStart -= 1;
	}

	let mut LineEnd = End;

	while LineEnd < Bytes.len() && Bytes[LineEnd] != b'\n' {
		LineEnd += 1;
	}

	let Alone = Source.get(LineStart..Start).unwrap_or("").trim().is_empty()
		&& Source.get(End..LineEnd).unwrap_or("").trim().is_empty();

	match Alone {
		true => {
			let After = match LineEnd < Bytes.len() {
				true => LineEnd + 1,

				false => LineEnd,
			};

			(LineStart, After)
		},

		false => (Start, End),
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{VariableDeclaration, VariableDeclarator};
