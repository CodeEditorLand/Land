//! # Syntactic::TypeScript::Rewrite::Call::Argument: one rendered call argument

/// Replace the selected call argument with an OXC-rendered expression.
///
/// The callee matches either an identifier name or a static member property
/// name, for example `require` or `localize` in `nls.localize`.
///
/// # Errors
///
/// Returns `Fault::Parse` for syntax diagnostics, `Fault::Emit` when
/// `Replacement` is not one complete expression, `Fault::Missing` when no call
/// matches, or `Fault::Refusal` when the edits overlap or drift.
pub fn Fn(
	Source: &str,

	FilePath: &str,

	Callee: &str,

	Index: usize,

	Replacement: &str,
) -> Result<String, Fault> {
	let Replacement = Emit::Expression::Fn(Replacement).map_err(Fault::Emit)?;

	let Callee = Callee.to_string();

	crate::TypeScript::Rewrite::Fn::Fn(
		Source,
		FilePath,
		move |Program, Edits| {
			let mut Collector =
				Collector { Callee: Callee.clone(), Index, Spans: Vec::new() };

			Traverse::Fn(Program, &mut Collector);

			if Collector.Spans.is_empty() {
				return Err(Fault::Missing(format!(
					"call `{}` argument {}",
					Collector.Callee, Collector.Index
				)));
			}

			for Span in Collector.Spans {
				Edits.Replace(Span, Replacement.clone())?;
			}

			Ok(())
		},
	)
}

/// The argument spans one walk found.
struct Collector {
	Callee: String,

	Index: usize,

	Spans: Vec<Span>,
}

impl<'a> Visit<'a> for Collector {
	fn visit_call_expression(&mut self, It: &CallExpression<'a>) {
		let Name = match &It.callee {
			Expression::Identifier(Each) => Some(Each.name.as_str()),

			Expression::StaticMemberExpression(Each) => {
				Some(Each.property.name.as_str())
			},

			_ => None,
		};

		if Name == Some(self.Callee.as_str()) {
			if let Some(Argument) = It.arguments.get(self.Index) {
				self.Spans.push(Argument.span());
			}
		}

		walk::walk_call_expression(self, It);
	}
}

use oxc_ast::ast::{CallExpression, Expression};
use oxc_span::{GetSpan, Span};

use crate::TypeScript::{
	Emit,
	Rewrite::Fault::RewriteFaultEnum as Fault,
	Traverse::{self, Visit, walk},
};
