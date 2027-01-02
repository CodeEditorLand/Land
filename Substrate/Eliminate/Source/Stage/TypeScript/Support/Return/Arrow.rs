//! # Eliminate::Stage::TypeScript::Support::Return::Arrow: an arrow block body to a concise body
//!
//! ## Contract
//!
//! - `Fn(Source:&str, Arrow:&ArrowFunctionExpression) -> Option<(usize, usize, String)>`:
//!   the byte edit replacing a block body holding only `return <expression>;`
//!   with the parenthesised expression body, or `None` when the body is not that
//!   shape.
//!
//! ## Limits
//!
//! - Parameters, type parameters, `async` and the return type are untouched.

/// The byte edit replacing a single-return block body with a concise body.
pub(in crate::Stage::TypeScript) fn Fn(
	Source: &str,

	Arrow: &ArrowFunctionExpression<'_>,
) -> Option<(usize, usize, String)> {
	let ArrowFunctionBody::FunctionBody(Body) = &Arrow.body else {
		return None;
	};

	let (ExprSpan, Parens) = super::Block::Fn(Source, Body)?;

	let Text =
		Source.get(ExprSpan.start as usize..ExprSpan.end as usize)?;

	let Replacement = match Parens {
		true => format!("({Text})"),

		false => Text.to_string(),
	};

	Some((Body.span.start as usize, Body.span.end as usize, Replacement))
}

use Syntactic::TypeScript::Oxc::Ast::ast::{ArrowFunctionBody, ArrowFunctionExpression};
