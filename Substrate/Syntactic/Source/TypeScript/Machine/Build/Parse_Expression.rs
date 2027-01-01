//! # Syntactic::TypeScript::Machine::Build::Parse_Expression: Parse_Expression

/// Parse one authored expression text with OXC and return its expression
/// through the one shared `Parse::Expression::Fn` boundary.
pub(in crate::TypeScript::Machine) fn Fn<'a>(
	Text:&str,

	Allocator:&'a Allocator,
) -> Result<Expression<'a>, String> {

	let Source = Allocator.alloc_str(Text);

	match crate::TypeScript::Parse::Expression::Fn(
		Allocator,

		Source,

		SourceType::ts(),
	) {
		Ok(Expression) => Ok(Expression),

		Err(Diagnostics) => {
			let Messages = Diagnostics
				.iter()
				.map(|Each| Each.Body.Message.clone())
				.collect::<Vec<_>>()
				.join("; ");

			Err(format!(
				"TypeScript machine: invalid expression `{Text}`: {Messages}"
			))
		},
	}
}

use oxc_allocator::Allocator;

use oxc_ast::ast::Expression;

use oxc_span::SourceType;
