//! # Syntactic::TypeScript::Machine::Convert::From_Array: From_Array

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

use crate::TypeScript::Machine::Entry::Read::Fn as Read;
use crate::TypeScript::Machine::Convert::From_Object::Fn as From_Object;
use crate::TypeScript::Model as Model;

/// Read one rendered array back into a model value.
pub(in crate::TypeScript::Machine) fn Fn(One:&oxc_ast::ast::ArrayExpression<'_>) -> Option<Model::Value::Enum> {
	let mut Items:Vec<Model::Value::Enum> = Vec::new();

	for Each in &One.elements {
		let Read = match Each {
			ArrayExpressionElement::ObjectExpression(Inner) => {
				From_Object(Inner)
			},

			ArrayExpressionElement::ArrayExpression(Inner) => Fn(Inner),

			ArrayExpressionElement::StringLiteral(Inner) => {
				Some(Model::Value::Enum::String(Inner.value.as_str()?.to_string()))
			},

			ArrayExpressionElement::BooleanLiteral(Inner) => {
				Some(Model::Value::Enum::Bool(Inner.value))
			},

			ArrayExpressionElement::NullLiteral(_) => Some(Model::Value::Enum::Null),

			ArrayExpressionElement::NumericLiteral(Inner) => {
				Some(Model::Value::Enum::Number(Inner.value))
			},

			_ => None,
		};

		Items.push(Read?);
	}

	Some(Model::Value::Enum::Array(Items))
}
