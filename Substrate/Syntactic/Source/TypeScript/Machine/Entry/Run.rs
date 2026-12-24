//! # Syntactic::TypeScript::Machine::Entry::Run: Run

/// Read, compose, validate, render and diff one module in one call.
///
/// # Errors
///
/// Returns the first read, collision, render, round-trip or tsrs type-check
/// refusal.
pub fn Fn(
	Source:&str,

	Patches:&[(String, Model::Value::Enum)],
) -> Result<String, String> {
	Run_At(
		Source,
		Patches,
		Path::new("Element/Generated/TypeScript/Generated.ts"),
	)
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

use crate::TypeScript::Machine::Entry::Run_At::Fn as Run_At;
use crate::TypeScript::Model as Model;
