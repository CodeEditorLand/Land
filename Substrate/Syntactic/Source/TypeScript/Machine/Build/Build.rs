//! # Syntactic::TypeScript::Machine::Build::Build: Build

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

use crate::TypeScript::Machine::Build::Build_Array::Fn as Build_Array;
use crate::TypeScript::Machine::Build::Build_Object::Fn as Build_Object;
use crate::TypeScript::Machine::Build::Parse_Expression::Fn as Parse_Expression;
use crate::TypeScript::Machine::Build::Build_Type::Fn as Build_Type;
use crate::TypeScript::Machine::Build::Parse_Type::Fn as Parse_Type;
use crate::TypeScript::Model as Model;

/// Build the OXC expression for one model value.
pub(in crate::TypeScript::Machine) fn Fn<'a>(
	Value:&Model::Value::Enum,

	Allocator:&'a Allocator,
) -> Result<Expression<'a>, String> {
	let Builder = AstBuilder::new(Allocator);

	match Value {
		Model::Value::Enum::String(Text) => {
			Ok(Expression::new_string_literal(
				SPAN,
				Allocator.alloc_str(Text),
				None,
				&Builder,
			))
		},

		Model::Value::Enum::Number(Value) => {
			Ok(Expression::new_numeric_literal(SPAN, *Value, None, &Builder))
		},

		Model::Value::Enum::Bool(Value) => {
			Ok(Expression::new_boolean_literal(SPAN, *Value, &Builder))
		},

		Model::Value::Enum::Null => Ok(Expression::new_null_literal(SPAN, &Builder)),

		Model::Value::Enum::Array(Items)
		| Model::Value::Enum::Array_Inline(Items)
		| Model::Value::Enum::InlineArray(Items) => Build_Array(Items, Allocator),

		Model::Value::Enum::Object(Members) => {
			Build_Object(Members, false, Allocator)
		},

		Model::Value::Enum::Object_Compact(Members)
		| Model::Value::Enum::Object_Spaced(Members)
		| Model::Value::Enum::InlineObject(Members)
		| Model::Value::Enum::InlineObject_Optional(Members) => {
			Build_Object(Members, true, Allocator)
		},

		Model::Value::Enum::AsConst(Inner) => {
			let Inner = Fn(Inner, Allocator)?;

			let Const = TSType::new_ts_type_reference(
				SPAN,
				TSTypeName::new_identifier_reference(
					SPAN,
					Allocator.alloc_str("const"),
					&Builder,
				),
				None,
				&Builder,
			);

			Ok(Expression::new_ts_as_expression(SPAN, Inner, Const, &Builder))
		},

		Model::Value::Enum::Satisfies(Inner, Tail) => {
			let Inner = Fn(Inner, Allocator)?;

			let Tail = Build_Type(Tail, Allocator)?;

			Ok(Expression::new_ts_satisfies_expression(
				SPAN, Inner, Tail, &Builder,
			))
		},

		Model::Value::Enum::Reference(Name) => {
			Ok(Expression::new_identifier(
				SPAN,
				Allocator.alloc_str(Name),
				&Builder,
			))
		},

		Model::Value::Enum::Call { Name, Generic, Args } => {
			let Callee = Expression::new_identifier(
				SPAN,
				Allocator.alloc_str(Name),
				&Builder,
			);

			let Type_Arguments = match Generic.is_empty() {
				true => None,

				false => {
					let mut Params:oxc_allocator::Vec<'a, TSType<'a>> =
						oxc_allocator::Vec::new_in(&Builder);

					for Each in Generic {
						Params.push(Parse_Type(Each, Allocator)?);
					}

					Some(TSTypeParameterInstantiation::boxed(
						SPAN, Params, &Builder,
					))
				},
			};

			let mut Arguments:oxc_allocator::Vec<'a, Argument<'a>> =
				oxc_allocator::Vec::new_in(&Builder);

			for Each in Args {
				Arguments.push(Argument::from(Fn(Each, Allocator)?));
			}

			Ok(Expression::new_call_expression(
				SPAN,
				Callee,
				Type_Arguments,
				Arguments,
				false,
				&Builder,
			))
		},

		Model::Value::Enum::Raw(Text) => Parse_Expression(Text, Allocator),

		Model::Value::Enum::Union(_) => {
			Err(String::from(
				"TypeScript machine: a union is not an expression",
			))
		},
	}
}
