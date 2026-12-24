//! # Syntactic::TypeScript::Machine::Apply::Apply_Variable: Apply_Variable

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
use crate::TypeScript::Machine::Read::Declaration::Fn as Declaration;
use crate::TypeScript::Model as Model;

/// Apply one generated value to a parsed variable declaration.
pub(in crate::TypeScript::Machine) fn Fn<'a>(
	Decl:&mut VariableDeclaration<'a>,

	Declaration:&Model::Declare::Patch::Struct,

	Allocator:&'a Allocator,
) -> Result<bool, String> {
	for First in &mut Decl.declarations {
		let Some(ID) = First.id.get_identifier_name() else {
			continue;
		};

		if ID.to_string() != Declaration.Name {
			continue;
		}

		match Declaration.Kind {
			Model::Declare::Kind::Enum::Const
			| Model::Declare::Kind::Enum::Object
			| Model::Declare::Kind::Enum::Array
			| Model::Declare::Kind::Enum::Diagram => {
				First.init = Some(Build(&Declaration.Value, Allocator)?);
			},

			Model::Declare::Kind::Enum::Declare => {},

			_ => {
				return Err(format!(
					"TypeScript machine: declaration `{}` is not a variable",
					Declaration.Name
				));
			},
		}

		return Ok(true);
	}

	Ok(false)
}
