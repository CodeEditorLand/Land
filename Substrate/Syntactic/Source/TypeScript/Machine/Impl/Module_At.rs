//! # Syntactic::TypeScript::Machine::Impl::Module_At: Module_At

impl super::super::super::Struct {

	/// Render one whole module and type-check it as if it were written at `At`.
	///
	/// # Errors
	///
	/// Returns the first declaration, parse or tsrs type-check reason.
	pub fn Module_At(
		Module:&Model::Module::Struct,

		At:&Path,
	) -> Result<String, String> {
		let Source = Module_Source(Module)?;

		let Allocator = Allocator::default();

		let Parsed = crate::TypeScript::Parse::Fn::Fn(
			&Allocator,

			&Source,

			SourceType::ts(),
		);

		if !Parsed.diagnostics.is_empty() {
			let Messages = Parsed
				.diagnostics
				.iter()
				.map(|Each| Each.to_string())
				.collect::<Vec<_>>()
				.join("; ");

			return Err(format!(
				"generated TypeScript does not parse: {Messages}"
			));
		}

		let mut Program = Parsed.program;

		for Each in &Module.Sections {
			match Each {
				Model::Module::Section::Enum::Declaration(Declaration) => {
					Apply_Declaration(&mut Program, Declaration, &Allocator)?;
				},

				Model::Module::Section::Enum::Type(Declaration) => {
					Apply_Type_Decl(&mut Program, Declaration, &Allocator)?;
				},

				Model::Module::Section::Enum::Text(_)

				| Model::Module::Section::Enum::Import(_) => {},
			}
		}

		let Code = Render_Program(&Program);

		Validate_Module(&Code, Module)?;

		Validate::Gate::Fn("generated TypeScript", &Code, At)?;

		Ok(Code)
	}
}

use std::{collections::BTreeSet, path::Path};

use oxc_allocator::Allocator;

use oxc_ast::{
	ast::{
		Argument,
		ArrayExpressionElement,
		Declaration as OxcDeclaration,
		Expression,
		ObjectExpression,
		ObjectPropertyKind,
		Program,
		PropertyKey,
		Statement,
		TSInterfaceBody,
		TSLiteral,
		TSSignature,
		TSTupleElement,
		TSType,
		TSTypeAliasDeclaration,
		TSTypeAnnotation,
		TSTypeName,
		TSTypeOperatorOperator,
		TSTypeParameterInstantiation,
		VariableDeclaration,
	},
	builder::AstBuilder,
};

use oxc_codegen::Codegen;

use oxc_span::{GetSpan, SPAN, SourceType};

use crate::TypeScript::{
	Machine::{
		Apply::{
			Apply_Declaration::Fn as Apply_Declaration,
			Apply_Type_Decl::Fn as Apply_Type_Decl,
			Validate_Module::Fn as Validate_Module,
		},
		Entry::{Module::Fn as Module, Module_At::Fn as Module_At},
		Read::Declaration::Fn as Declaration,
		Render::{
			Module_Source::Fn as Module_Source,
			Render_Program::Fn as Render_Program,
		},
	},
	Model,
	Validate,
};
