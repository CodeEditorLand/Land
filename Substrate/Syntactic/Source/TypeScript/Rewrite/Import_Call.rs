//! # Syntactic::TypeScript::Rewrite::Import_Call: literal dynamic-import argument

/// Replace every `import(<Argument>)` argument with a string literal.
///
/// # Errors
///
/// Returns `Fault::Parse` for syntax diagnostics, `Fault::Missing` when no
/// computed import names `Argument`, or `Fault::Refusal` when the edits
/// overlap or drift.
pub fn Fn(
	Source: &str,

	FilePath: &str,

	Argument: &str,

	Target: &str,
) -> Result<String, Fault> {
	let Literal = Emit::String::Fn(Target);

	let Argument = Argument.to_string();

	crate::TypeScript::Rewrite::Fn::Fn(
		Source,
		FilePath,
		move |Program, Edits| {
			let mut Collector =
				Collector { Argument: Argument.clone(), Spans: Vec::new() };

			Traverse::Fn(Program, &mut Collector);

			if Collector.Spans.is_empty() {
				return Err(Fault::Missing(format!(
					"computed import `{}`",
					Collector.Argument
				)));
			}

			for Span in Collector.Spans {
				Edits.Replace(Span, Literal.clone())?;
			}

			Ok(())
		},
	)
}

/// The computed-import argument spans one walk found.
struct Collector {
	Argument: String,

	Spans: Vec<Span>,
}

impl<'a> Visit<'a> for Collector {
	fn visit_import_expression(&mut self, It: &ImportExpression<'a>) {
		if let Expression::Identifier(ID) = &It.source {
			if ID.name.as_str() == self.Argument.as_str() {
				self.Spans.push(ID.span);
			}
		}

		walk::walk_import_expression(self, It);
	}
}

use oxc_ast::ast::{Expression, ImportExpression};
use oxc_span::Span;

use crate::TypeScript::{
	Emit,
	Rewrite::Fault::RewriteFaultEnum as Fault,
	Traverse::{self, Visit, walk},
};
