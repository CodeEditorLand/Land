//! # Syntactic::TypeScript::Machine::Impl::Round_Trip: Round_Trip

impl super::super::super::TypeScriptMachine {

	/// Round-trip every rendered patch back to its `Model::Value::ModelValueEnum`.
	///
	/// # Errors
	///
	/// Returns a parse diagnostic or a value mismatch.
	pub(in crate::TypeScript::Machine) fn Round_Trip(
		&self,
	) -> Result<(), String> {
		let Allocator = Allocator::default();

		let Parsed = crate::TypeScript::Parse::Fn::Fn(
			&Allocator,

			&self.Output,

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
				"rendered TypeScript does not parse: {Messages}"
			));
		}

		for Each in &self.Patches {
			if !Matches(
				&Each.Body.Value,

				Find_Initializer(&Parsed.program, &Each.Body.Name).ok_or_else(
					|| {
						format!(
							"TypeScript machine: rendered source has no initializer \
						 for `{}`",
							Each.Body.Name
						)
					},
				)?,

				&self.Output,

				&Allocator,
			) {
				return Err(format!(
					"TypeScript machine: `{}` did not round-trip its \
					 generated value",
					Each.Body.Name
				));
			}
		}

		Ok(())
	}
}

use std::path::Path;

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

use crate::TypeScript::Machine::{
	Build::Matches::Fn as Matches,
	Read::Find_Initializer::Fn as Find_Initializer,
};
