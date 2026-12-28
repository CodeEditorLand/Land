//! # Syntactic::TypeScript::Machine::Read::Find_Initializer: Find_Initializer

/// Find the initialiser of one named declaration in a parsed program.
pub(in crate::TypeScript::Machine) fn Fn<'a, 'b>(
	Program:&'b Program<'a>,

	Name:&str,
) -> Option<&'b Expression<'a>> {

	for Each in &Program.body {
		if let Some(Init) = Initializer(Each, Name) {
			return Some(Init);
		}
	}

	None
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

use crate::TypeScript::Machine::Read::Initializer::Fn as Initializer;
