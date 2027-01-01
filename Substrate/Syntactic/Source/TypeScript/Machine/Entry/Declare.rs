//! # Syntactic::TypeScript::Machine::Entry::Declare: Declare

/// Parse one authored `declare var Name: Type;` declaration; the free-function
/// alias for `Machine::Declare`.
///
/// # Errors
///
/// Returns a refusal when the text is not a parseable `declare var`.
pub fn Fn(Text:&str) -> Result<Model::Declare::Patch::DeclarePatch, String> {

	Machine::Declare(Text)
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

use crate::TypeScript::{Machine::TypeScriptMachine as Machine, Model};
