//! # Eliminate::Stage::TypeScript::Support::Return::Block: the one return expression of a block body
//!
//! ## Contract
//!
//! - `Fn(Source:&str, Body:&FunctionBody) -> Option<(Span, bool)>`: the
//!   expression span and whether a concise body needs parentheses when the block
//!   holds only `return <expression>;`, has no directives and carries no comment
//!   outside the expression; `None` otherwise.
//!
//! ## Limits
//!
//! - Comments outside the return expression are not carried into a concise
//!   body; such a block is kept.

/// The expression span and whether a concise body needs parentheses.
pub(in crate::Stage::TypeScript) fn Fn(
	Source: &str,

	Body: &FunctionBody<'_>,
) -> Option<(Span, bool)> {
	match Body.directives.is_empty() {
		true => {},

		false => return None,
	}

	match Body.statements.len() == 1 {
		true => {},

		false => return None,
	}

	let Statement::ReturnStatement(Return) = &Body.statements[0] else {
		return None;
	};

	let Some(Argument) = &Return.argument else {
		return None;
	};

	let ExprSpan = Argument.span();

	let Head =
		Source.get(Body.span.start as usize..ExprSpan.start as usize)?;

	let Tail = Source.get(ExprSpan.end as usize..Body.span.end as usize)?;

	let Text =
		Source.get(ExprSpan.start as usize..ExprSpan.end as usize)?;

	match Head.contains("//")
		|| Head.contains("/*")
		|| Tail.contains("//")
		|| Tail.contains("/*")
	{
		true => None,

		false => {
			Some((ExprSpan, NeedsParens(Argument) || Text.starts_with('{')))
		},
	}
}

/// Whether a concise arrow body must parenthesise the expression.
fn NeedsParens(Expression: &Expression<'_>) -> bool {
	matches!(
		Expression,
		Expression::ObjectExpression(_) | Expression::SequenceExpression(_)
	)
}

use Syntactic::TypeScript::Oxc::{
	Ast::ast::{Expression, FunctionBody, Statement},
	GetSpan,
	Span,
};