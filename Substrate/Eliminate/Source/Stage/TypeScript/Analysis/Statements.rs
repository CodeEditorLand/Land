//! # Eliminate::Stage::TypeScript::Analysis::Statements: the spans of a container's statement list

/// The spans of the statement list a container holds, or `None` for a
/// container kind this walker does not index.
pub(in crate::Stage::TypeScript) fn Fn(
	Kind: &AstKind<'_>,
) -> Option<Vec<Span>> {
	match Kind {
		AstKind::BlockStatement(Block) => {
			Some(Block.body.iter().map(|Each| Each.span()).collect())
		},

		AstKind::FunctionBody(Body) => {
			Some(Body.statements.iter().map(|Each| Each.span()).collect())
		},

		AstKind::Program(Prog) => {
			Some(Prog.body.iter().map(|Each| Each.span()).collect())
		},

		AstKind::SwitchCase(Case) => {
			Some(Case.consequent.iter().map(|Each| Each.span()).collect())
		},

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::{Ast::AstKind, GetSpan, Span};
