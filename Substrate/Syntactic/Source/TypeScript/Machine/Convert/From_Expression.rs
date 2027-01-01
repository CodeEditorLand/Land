//! # Syntactic::TypeScript::Machine::Convert::From_Expression: From_Expression

/// Read one rendered expression back into a model value.
pub(in crate::TypeScript::Machine) fn Fn(
	Each: &Expression<'_>,

	Allocator: &Allocator,
) -> Option<Model::Value::ModelValueEnum> {
	match Each {
		Expression::StringLiteral(One) => {
			Some(Model::Value::ModelValueEnum::String(
				One.value.as_str()?.to_string(),
			))
		},

		Expression::BooleanLiteral(One) => {
			Some(Model::Value::ModelValueEnum::Bool(One.value))
		},

		Expression::NullLiteral(_) => Some(Model::Value::ModelValueEnum::Null),

		Expression::NumericLiteral(One) => {
			Some(Model::Value::ModelValueEnum::Number(One.value))
		},

		Expression::ArrayExpression(One) => From_Array(One, Allocator),

		Expression::ObjectExpression(One) => From_Object(One, Allocator),

		Expression::Identifier(One) => {
			Some(Model::Value::ModelValueEnum::Reference(One.name.to_string()))
		},

		Expression::CallExpression(One) => From_Call(One, Allocator),

		Expression::ParenthesizedExpression(One) => {
			Fn(&One.expression, Allocator)
		},

		Expression::TSAsExpression(One) => {
			let Inner = Fn(&One.expression, Allocator)?;

			match Is_Const(&One.type_annotation) {
				true => {
					Some(Model::Value::ModelValueEnum::AsConst(Box::new(Inner)))
				},

				false => None,
			}
		},

		Expression::TSSatisfiesExpression(One) => {
			let Inner = Fn(&One.expression, Allocator)?;

			let Tail = From_Type(&One.type_annotation)?;

			Some(Model::Value::ModelValueEnum::Satisfies(Box::new(Inner), Tail))
		},

		_ => None,
	}
}

/// Read one rendered generic call back into a model call: the callee is a
/// bare identifier, every type argument renders canonically through OXC and
/// every argument is itself a model expression.
fn From_Call(
	One: &oxc_ast::ast::CallExpression<'_>,

	Allocator: &Allocator,
) -> Option<Model::Value::ModelValueEnum> {
	if One.optional {
		return None;
	}

	let Expression::Identifier(Callee) = One.callee.without_parentheses()
	else {
		return None;
	};

	let mut Generic: Vec<String> = Vec::new();

	if let Some(Arguments) = &One.type_arguments {
		for Each in &Arguments.params {
			Generic.push(Type_Text(&From_Type(Each)?, Allocator).ok()?);
		}
	}

	let mut Args: Vec<Model::Value::ModelValueEnum> = Vec::new();

	for Each in &One.arguments {
		Args.push(Fn(Each.as_expression()?, Allocator)?);
	}

	Some(Model::Value::ModelValueEnum::Call {
		Name: Callee.name.to_string(),

		Generic,

		Args,
	})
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
	Machine::{
		Convert::{
			From_Array::Fn as From_Array,
			From_Object::Fn as From_Object,
			From_Type::Fn as From_Type,
			Is_Const::Fn as Is_Const,
		},
		Render::Type_Text::Fn as Type_Text,
	},
	Model,
};
