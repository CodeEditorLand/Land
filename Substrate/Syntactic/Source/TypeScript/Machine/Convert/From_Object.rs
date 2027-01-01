//! # Syntactic::TypeScript::Machine::Convert::From_Object: From_Object

/// Read one rendered object back into a model value.
pub(in crate::TypeScript::Machine) fn Fn(
	One:&ObjectExpression<'_>,

	Allocator:&Allocator,
) -> Option<Model::Value::ModelValueEnum> {

	let mut Members:Vec<(String, Model::Value::ModelValueEnum)> = Vec::new();

	for Each in &One.properties {
		let ObjectPropertyKind::ObjectProperty(Each) = Each else {
			return None;
		};

		Members.push((
			match &Each.key {
				PropertyKey::StaticStringLiteral(Text) => {
					Text.value.as_str()?.to_string()
				},

				PropertyKey::StaticIdentifier(ID) => ID.name.to_string(),

				// A computed identifier key `[Name]` is what `Build_Object`
				// produces for a bracketed model key; keep the brackets so the
				// read-back equals the authored key.
				PropertyKey::Identifier(ID) => format!("[{}]", ID.name),

				_ => return None,
			},

			From_Expression(&Each.value, Allocator)?,
		));
	}

	Some(Model::Value::ModelValueEnum::Object(Members))
}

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
	Machine::Convert::From_Expression::Fn as From_Expression,
	Model,
};
