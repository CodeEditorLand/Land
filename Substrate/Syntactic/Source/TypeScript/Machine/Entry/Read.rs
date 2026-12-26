//! # Syntactic::TypeScript::Machine::Entry::Read: Read

/// Read and parse one module; the free-function alias for `Machine::Read`.
///
/// # Errors
///
/// Returns a parse diagnostic, a duplicate declaration, or a malformed
/// declaration inventory.
pub fn Fn(Text:&str) -> Result<Machine, String> { Machine::Read(Text) }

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

use crate::TypeScript::Machine::Struct as Machine;
