//! # Syntactic::TypeScript::Machine::Contract::Commit: Commit

/// The effect intent a `Commit` returns; the caller performs the write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// Whether the rendered bytes differ from the source.
	pub Changed:bool,

	/// The rendered bytes the write stage would persist.
	pub Bytes:Vec<u8>,

	/// Whether the caller should write (`Changed` and not a dry run).
	pub Write:bool,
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
