//! # Syntactic::TypeScript::Machine::Entry::Module_At: Module_At

/// Render one whole module and type-check it at `At`; the free-function alias
/// for `Machine::Module_At`.
///
/// # Errors
///
/// Returns the first declaration, parse or tsrs type-check reason.
pub fn Fn(Module:&Model::Module::Struct, At:&Path) -> Result<String, String> {
	Machine::Module_At(Module, At)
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
use crate::TypeScript::Machine::Entry::Module::Fn as Module;
use crate::TypeScript::Model as Model;
