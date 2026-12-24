//! # Syntactic::TypeScript::Machine::Convert::From_Expression: From_Expression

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

use crate::TypeScript::Machine::Convert::Is_Const::Fn as Is_Const;
use crate::TypeScript::Machine::Convert::From_Type::Fn as From_Type;
use crate::TypeScript::Machine::Convert::From_Array::Fn as From_Array;
use crate::TypeScript::Machine::Convert::From_Object::Fn as From_Object;
use crate::TypeScript::Model as Model;

/// Read one rendered expression back into a model value.
pub(in crate::TypeScript::Machine) fn Fn(Each:&Expression<'_>) -> Option<Model::Value::Enum> {
	match Each {
		Expression::StringLiteral(One) => {
			Some(Model::Value::Enum::String(One.value.as_str()?.to_string()))
		},

		Expression::BooleanLiteral(One) => Some(Model::Value::Enum::Bool(One.value)),

		Expression::NullLiteral(_) => Some(Model::Value::Enum::Null),

		Expression::NumericLiteral(One) => {
			Some(Model::Value::Enum::Number(One.value))
		},

		Expression::ArrayExpression(One) => From_Array(One),

		Expression::ObjectExpression(One) => From_Object(One),

		Expression::TSAsExpression(One) => {
			let Inner = Fn(&One.expression)?;

			match Is_Const(&One.type_annotation) {
				true => Some(Model::Value::Enum::AsConst(Box::new(Inner))),

				false => None,
			}
		},

		Expression::TSSatisfiesExpression(One) => {
			let Inner = Fn(&One.expression)?;

			let Tail = From_Type(&One.type_annotation)?;

			Some(Model::Value::Enum::Satisfies(Box::new(Inner), Tail))
		},

		_ => None,
	}
}
