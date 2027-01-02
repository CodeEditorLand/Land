//! # Eliminate::Stage::TypeScript::Support::Export::Replace: the expression an inlined default export carries
//!
//! ## Contract
//!
//! - `Fn(Source:&str, Decl:&VariableDeclarator, Init:&Expression) -> Option<String>`:
//!   the exported expression text: the initialiser byte slice, wrapped in
//!   parentheses when it is a sequence, function or class expression (any form
//!   that would parse as a declaration or a comma sequence at `export default`),
//!   or `(<initialiser> satisfies <Type>)` when the declarator has a type
//!   annotation, with a sequence initialiser parenthesised before `satisfies`.
//!
//! ## Limits
//!
//! - Does not re-emit or reformat the expression; authored bytes inside the
//!   initialiser and type annotation survive.

/// The exported expression text for one inlined default export.
pub(in crate::Stage::TypeScript) fn Fn(
	Source: &str,

	Decl: &VariableDeclarator<'_>,

	Init: &Expression<'_>,
) -> Option<String> {
	let Span = Init.span();

	let Text = Source.get(Span.start as usize..Span.end as usize)?;

	match &Decl.type_annotation {
		Some(Annotation) => {
			let TypeSpan = Annotation.type_annotation.span();

			let TypeText =
				Source.get(TypeSpan.start as usize..TypeSpan.end as usize)?;

			let Inner = match Init {
				Expression::SequenceExpression(_) => format!("({Text})"),

				_ => Text.to_string(),
			};

			Some(format!("({Inner} satisfies {TypeText})"))
		},

		None => {
			match NeedsParens(Init, Text) {
				true => Some(format!("({Text})")),

				false => Some(Text.to_string()),
			}
		},
	}
}

/// Whether the expression needs parentheses at `export default`.
fn NeedsParens(Init: &Expression<'_>, Text: &str) -> bool {
	matches!(
		Init,
		Expression::SequenceExpression(_)
			| Expression::FunctionExpression(_)
			| Expression::ClassExpression(_)
	) || Text.starts_with("function")
		|| Text.starts_with("async function")
		|| Text.starts_with("class")
}

use Syntactic::TypeScript::Oxc::{
	Ast::ast::{Expression, VariableDeclarator},
	GetSpan,
};
