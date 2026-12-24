//! # Syntactic::TypeScript::Machine::Render::Render_Stub: Render_Stub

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

use crate::TypeScript::Machine::Build::Build::Fn as Build;
use crate::TypeScript::Machine::Render::Render_Program::Fn as Render_Program;
use crate::TypeScript::Model as Model;

/// Parse one stub module, replace its first declarator initialiser with the
/// generated value and return the OXC-rendered text.
pub(in crate::TypeScript::Machine) fn Fn(Stub:&str, Value:&Model::Value::Enum) -> Result<String, String> {
	let Allocator = Allocator::default();

	let mut Parsed = crate::TypeScript::Parse::Fn::Fn(&Allocator, Stub, SourceType::ts());

	if !Parsed.diagnostics.is_empty() {
		let Messages = Parsed
			.diagnostics
			.iter()
			.map(|Each| Each.to_string())
			.collect::<Vec<_>>()
			.join("; ");

		return Err(format!(
			"generated TypeScript stub does not parse: {Messages}"
		));
	}

	let mut Replaced = false;

	for Each in &mut Parsed.program.body {
		let Decl = match Each {
			Statement::VariableDeclaration(Decl) => Some(&mut **Decl),

			Statement::ExportDeclaration(One) => {
				match &mut One.declaration {
					OxcDeclaration::VariableDeclaration(Decl) => {
						Some(&mut **Decl)
					},

					_ => None,
				}
			},

			_ => None,
		};

		let Some(Decl) = Decl else {
			continue;
		};

		let Some(First) = Decl.declarations.first_mut() else {
			continue;
		};

		First.init = Some(Build(Value, &Allocator)?);

		Replaced = true;

		break;
	}

	if !Replaced {
		return Err(String::from(
			"TypeScript machine: stub has no declarator to replace",
		));
	}

	Ok(Render_Program(&Parsed.program))
}
