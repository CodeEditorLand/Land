//! # Syntactic::TypeScript::Machine::Apply::Append: Append

/// Append one new declaration built as a typed OXC AST node and rendered
/// through the shared program emitter.
pub(in crate::TypeScript::Machine) fn Fn(
	Source:&str,

	Name:&str,

	Value:&Model::Value::ModelValueEnum,
) -> Result<String, String> {

	let Allocator = Allocator::default();

	let Init = Build(Value, &Allocator)?;

	let Declaration = Const(Name, Init, &Allocator);

	let Builder = AstBuilder::new(&Allocator);

	let Export = Statement::new_export_declaration(SPAN, Declaration, &Builder);

	let Program = Program::new(
		SPAN,

		SourceType::ts(),

		"",

		[],

		None,

		[],

		[Export],

		&Builder,
	);

	let Code = Render_Program(&Program);

	let Declaration = Code.trim_end();

	Ok(format!("{}\n\n{Declaration}\n", Source.trim_end()))
}

use oxc_allocator::Allocator;

use oxc_ast::{
	ast::{Program, Statement},
	builder::AstBuilder,
};

use oxc_span::{SPAN, SourceType};

use crate::TypeScript::{
	Emit::Const::Fn as Const,
	Machine::{
		Build::Build::Fn as Build,
		Render::Render_Program::Fn as Render_Program,
	},
	Model,
};
