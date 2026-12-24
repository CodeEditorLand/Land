//! # Syntactic::TypeScript::Machine::Convert::From_Object: From_Object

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

use crate::TypeScript::Machine::Convert::From_Expression::Fn as From_Expression;
use crate::TypeScript::Model as Model;

/// Read one rendered object back into a model value.
pub(in crate::TypeScript::Machine) fn Fn(One:&ObjectExpression<'_>) -> Option<Model::Value::Enum> {
	let mut Members:Vec<(String, Model::Value::Enum)> = Vec::new();

	for Each in &One.properties {
		let ObjectPropertyKind::ObjectProperty(Each) = Each else {
			return None;
		};

		let Key = match &Each.key {
			PropertyKey::StaticStringLiteral(Text) => {
				Text.value.as_str()?.to_string()
			},

			PropertyKey::StaticIdentifier(ID) => ID.name.to_string(),

			_ => return None,
		};

		let Value = From_Expression(&Each.value)?;

		Members.push((Key, Value));
	}

	Some(Model::Value::Enum::Object(Members))
}
