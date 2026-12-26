//! # Syntactic::TypeScript::Machine::Build::Parse_Type: Parse_Type

/// Parse one authored type expression with OXC in the caller's arena.
pub(in crate::TypeScript::Machine) fn Fn<'a>(
	Text:&str,

	Allocator:&'a Allocator,
) -> Result<TSType<'a>, String> {

	let Stub = Allocator.alloc_str(&format!("type __Tail = {Text};"));

	let Parsed =
		crate::TypeScript::Parse::Fn::Fn(Allocator, Stub, SourceType::ts());

	if !Parsed.diagnostics.is_empty() {
		return Err(format!("TypeScript machine: invalid type `{Text}`"));
	}

	for Each in Parsed.program.body {
		if let Statement::TSTypeAliasDeclaration(Decl) = Each {
			return Ok(Decl.unbox().type_annotation);
		}
	}

	Err(format!("TypeScript machine: no type parsed for `{Text}`"))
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
