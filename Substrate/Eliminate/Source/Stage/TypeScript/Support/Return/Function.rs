//! # Eliminate::Stage::TypeScript::Support::Return::Function: a single-return function expression becomes an arrow
//!
//! ## Contract
//!
//! - `Fn(Source:&str, Nodes:&AstNodes, Semantic:&Semantic, NodeID:NodeId, Func:&Function) -> Option<(usize, usize, String)>`:
//!   the byte edit replacing an anonymous function expression (or anonymous
//!   default-export function declaration) whose body holds only
//!   `return <expression>;` with the matching arrow, or `None`.
//! - `MUST` keep the function when a body reads `this`, `super`, `arguments` or
//!   `new.target`, when it is a generator, when it has a `this` parameter or
//!   directives, when the function is named, when it is a method or accessor,
//!   when a comment sits outside the return expression, or when a variable-bound
//!   function's local references are not all plain calls (a constructor or
//!   member use keeps it; an export name is an external boundary, mechanism:
//!   `Await::CallsOnly`).
//!
//! ## Limits
//!
//! - A function expression in argument position is accepted because the
//!   existing single-use function inliner accepts callbacks; a consumer that
//!   constructs it with `new` is not detected.

/// The byte edit replacing a single-return function with an arrow.
pub(in crate::Stage::TypeScript) fn Fn(
	Source: &str,

	Nodes: &AstNodes<'_>,

	Semantic: &Semantic<'_>,

	NodeID: NodeId,

	Func: &Function<'_>,
) -> Option<(usize, usize, String)> {
	match Func.r#type {
		FunctionType::FunctionExpression => {},

		FunctionType::FunctionDeclaration => {
			match Func.id.is_none()
				&& matches!(
					Nodes.parent_kind(NodeID),
					AstKind::ExportDefaultDeclaration(_)
				) {
				true => {},

				false => return None,
			}
		},

		_ => return None,
	}

	match Func.id.is_none()
		&& !Func.generator
		&& Func.this_param.is_none()
		&& !Func.declare
	{
		true => {},

		false => return None,
	}

	let Some(Body) = &Func.body else {
		return None;
	};

	match super::Block::Fn(Source, Body) {
		Some(_) => {},

		None => return None,
	}

	match crate::Stage::TypeScript::Support::Function::Forbidden::Fn(Body) {
		false => {},

		true => return None,
	}

	let Parent = Nodes.parent_kind(NodeID);

	match Func.r#type {
		FunctionType::FunctionExpression => {
			match Parent {
				AstKind::VariableDeclarator(Decl) => {
					match Decl.init.as_ref().map(|Each| Each.span())
						== Some(Func.span)
					{
						true => {},

						false => return None,
					}

					let BindingPattern::BindingIdentifier(Id) = &Decl.id else {
						return None;
					};

					let Symbol = Id.symbol_id.get()?;

					match crate::Stage::TypeScript::Support::Import::Await::CallsOnly(Nodes, Semantic, Symbol) {
						true => {},

						false => return None,
					}
				},

				AstKind::CallExpression(Call) => {
					match Call.callee.span() == Func.span {
						true => return None,

						false => {},
					}
				},

				AstKind::NewExpression(New) => {
					match New.callee.span() == Func.span {
						true => return None,

						false => {},
					}
				},

				_ => return None,
			}
		},

		FunctionType::FunctionDeclaration => {},

		_ => return None,
	}

	let ParamsStart = Func.params.span.start as usize;

	let ParamsEnd = Func.params.span.end as usize;

	let (ReturnStart, ReturnEnd) = match &Func.return_type {
		Some(Annotation) => {
			(Annotation.span.start as usize, Annotation.span.end as usize)
		},

		None => (ParamsEnd, ParamsEnd),
	};

	let Head = Source.get(Func.span.start as usize..ParamsStart)?;

	let Mid = Source.get(ParamsEnd..ReturnStart)?;

	let Gap = Source.get(ReturnEnd..Body.span.start as usize)?;

	let Tail = Source.get(Body.span.end as usize..Func.span.end as usize)?;

	match [Head, Mid, Gap, Tail]
		.iter()
		.any(|Text| Text.contains("//") || Text.contains("/*"))
	{
		true => return None,

		false => {},
	}

	let ParamsText = Source.get(ParamsStart..ParamsEnd)?;

	let ParamsText = match ParamsText.starts_with('(') {
		true => ParamsText.to_string(),

		false => format!("({ParamsText})"),
	};

	let ReturnText = match &Func.return_type {
		Some(Annotation) => Source.get(ReturnStart..ReturnEnd)?,

		None => "",
	};

	let (ExprSpan, Parens) = super::Block::Fn(Source, Body)?;

	let ExprText = Source.get(ExprSpan.start as usize..ExprSpan.end as usize)?;

	let ExprText = match Parens {
		true => format!("({ExprText})"),

		false => ExprText.to_string(),
	};

	let Async = match Func.r#async {
		true => "async ",

		false => "",
	};

	let Replacement =
		format!("{Async}{ParamsText}{ReturnText} => {ExprText}");

	Some((
		Func.span.start as usize,
		Func.span.end as usize,
		Replacement,
	))
}

use Syntactic::TypeScript::Oxc::{
	Ast::{AstKind, ast::{BindingPattern, Function, FunctionType}},
	GetSpan,
	Semantic::{AstNodes, NodeId, Semantic},
};
