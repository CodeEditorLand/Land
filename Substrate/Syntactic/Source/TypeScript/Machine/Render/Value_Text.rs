//! # Syntactic::TypeScript::Machine::Render::Value_Text: Value_Text

/// Render one value expression as text through the typed OXC AST builder and
/// the shared single-node emitter.
///
/// The expression is built inside a typed `const __Value = <Value>;`
/// declaration and printed in initializer position (the same context the
/// machine's program renderer uses), then the fixed declaration wrapper is
/// removed; no stub source text is parsed to obtain an initializer slot.
pub(in crate::TypeScript::Machine) fn Fn(
	Value:&Model::Value::ModelValueEnum,
) -> Result<String, String> {

	let Allocator = Allocator::default();

	let Built = Build(Value, &Allocator)?;

	let Declaration = Const("__Value", Built, &Allocator);

	let Statement = Statement::from(Declaration);

	let Code =
		crate::TypeScript::Emit::Node::Fn(&Statement, Context::default());

	Ok(Code
		.strip_prefix("const __Value = ")
		.and_then(|Each| Each.strip_suffix(";\n"))
		.unwrap_or(&Code)
		.to_string())
}

use oxc_allocator::Allocator;

use oxc_ast::ast::Statement;

use oxc_codegen::Context;

use crate::TypeScript::{
	Emit::Const::Fn as Const,
	Machine::Build::Build::Fn as Build,
	Model,
};
