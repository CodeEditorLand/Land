//! # Syntactic::TypeScript::Emit::Expression: one OXC-rendered expression

/// Parse and print one JavaScript or TypeScript expression through OXC.
///
/// # Errors
///
/// Returns `Fault::Parse` with structured diagnostics when `Text` is not one
/// complete expression.
pub fn Fn(Text:&str) -> Result<String, Fault> {

	let Allocator = Allocator::default();

	let Expression = Parse::Expression::Fn(&Allocator, Text, SourceType::ts())
		.map_err(Fault::Parse)?;

	let mut Codegen = Codegen::new();

	Codegen.print_expression(&Expression);

	Ok(Codegen.into_source_text())
}

use oxc_allocator::Allocator;

use oxc_codegen::Codegen;

use oxc_span::SourceType;

use crate::TypeScript::{Emit::Fault::EmitFaultEnum as Fault, Parse};
