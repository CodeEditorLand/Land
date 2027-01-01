//! # Syntactic::TypeScript::Machine::Convert::From_Array: From_Array

/// Read one rendered array back into a model value.
pub(in crate::TypeScript::Machine) fn Fn(
	One:&oxc_ast::ast::ArrayExpression<'_>,

	Allocator:&Allocator,
) -> Option<Model::Value::ModelValueEnum> {

	let mut Items:Vec<Model::Value::ModelValueEnum> = Vec::new();

	for Each in &One.elements {
		Items.push(From_Expression(Each.as_expression()?, Allocator)?);
	}

	Some(Model::Value::ModelValueEnum::Array(Items))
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
		Convert::From_Expression::Fn as From_Expression,
		Entry::Read::Fn as Read,
	},
	Model,
};
