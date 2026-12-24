//! # Syntactic::TypeScript::Machine::Entry::Module: Module

/// Render one whole module; the free-function alias for `Machine::Module`.
///
/// # Errors
///
/// Returns the first declaration, parse or tsrs type-check reason.
pub fn Fn(Module:&Model::Module::Struct) -> Result<String, String> {
	Machine::Module(Module)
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

use crate::TypeScript::Machine::Struct as Machine;
use crate::TypeScript::Model as Model;
