//! # Syntactic::TypeScript::Machine::Read::Expression_Kind: Expression_Kind

/// Classify one initialiser by its outer shape, unwrapping `as const` and
/// `satisfies` wrappers.
pub(in crate::TypeScript::Machine) fn Fn(
	Expression: &Expression,
) -> Model::Declare::Kind::DeclareKindEnum {
	match Expression {
		Expression::ObjectExpression(_) => {
			Model::Declare::Kind::DeclareKindEnum::Object
		},

		Expression::ArrayExpression(_) => {
			Model::Declare::Kind::DeclareKindEnum::Array
		},

		Expression::TSAsExpression(Inner) => Fn(&Inner.expression),

		Expression::TSSatisfiesExpression(Inner) => Fn(&Inner.expression),

		_ => Model::Declare::Kind::DeclareKindEnum::Const,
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
