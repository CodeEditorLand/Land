//! # Syntactic::TypeScript::Machine::Build::Build_Array: Build_Array

/// Build the OXC array expression for one model array.
pub(in crate::TypeScript::Machine) fn Fn<'a>(
	Items:&[Model::Value::Enum],

	Allocator:&'a Allocator,
) -> Result<Expression<'a>, String> {
	let Builder = AstBuilder::new(Allocator);

	let mut Elements:oxc_allocator::Vec<'a, ArrayExpressionElement<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	for Each in Items {
		Elements.push(ArrayExpressionElement::from(Build(Each, Allocator)?));
	}

	Ok(Expression::new_array_expression(SPAN, Elements, &Builder))
}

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
use crate::TypeScript::Model as Model;
