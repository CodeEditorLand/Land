//! # Syntactic::TypeScript::Machine::Build::Build_Type_Value: Build_Type_Value

/// Build the OXC type for one union value.
pub(in crate::TypeScript::Machine) fn Fn<'a>(
	Value:&Model::Value::ModelValueEnum,

	Allocator:&'a Allocator,
) -> Result<TSType<'a>, String> {

	let Builder = AstBuilder::new(Allocator);

	match Value {
		Model::Value::ModelValueEnum::Union(Items) => {
			let mut Types:oxc_allocator::Vec<'a, TSType<'a>> =
				oxc_allocator::Vec::new_in(&Builder);

			for Each in Items {
				let Literal = match Each {
					Model::Value::ModelValueEnum::String(Text) => {
						TSLiteral::new_string_literal(
							SPAN,

							Allocator.alloc_str(Text),

							None,

							&Builder,
						)
					},

					Model::Value::ModelValueEnum::Number(Value) => {
						TSLiteral::new_numeric_literal(
							SPAN, *Value, None, &Builder,
						)
					},

					Model::Value::ModelValueEnum::Bool(Value) => {
						TSLiteral::new_boolean_literal(SPAN, *Value, &Builder)
					},

					_ => {
						return Err(String::from(
							"TypeScript machine: unsupported union member",
						));
					},
				};

				Types
					.push(TSType::new_ts_literal_type(SPAN, Literal, &Builder));
			}

			Ok(TSType::new_ts_union_type(SPAN, Types, &Builder))
		},

		_ => Err(String::from("TypeScript machine: not a union value")),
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

use crate::TypeScript::Model;
