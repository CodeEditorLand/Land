//! # Syntactic::TypeScript::Parse::Expression: one OXC expression parse

/// Parse one expression with OXC; refuse syntax diagnostics.
///
/// # Errors
///
/// Returns the structured OXC diagnostics when `Text` is not one complete
/// expression of `Kind`.
pub fn Fn<'a>(
	Allocator:&'a Allocator,

	Text:&'a str,

	Kind:OxcSourceType,
) -> Result<Expression<'a>, Vec<Diagnostic>> {

	Parser::new(Allocator, Text, Kind).parse_expression().map_err(
		|Diagnostics| {
			crate::TypeScript::Parse::Report::Diagnostics(&Diagnostics)
		},
	)
}

use oxc_allocator::Allocator;

use oxc_ast::ast::Expression;

use oxc_parser::Parser;

use oxc_span::SourceType as OxcSourceType;

use crate::TypeScript::Parse::Diagnostic::ParseDiagnostic as Diagnostic;
