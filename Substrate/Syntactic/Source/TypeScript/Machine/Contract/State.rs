//! # Syntactic::TypeScript::Machine::Contract::State: State

/// The explicit TypeScript lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {
	/// Existing source is read and parsed.
	Read,

	/// Generated declarations are composed into the model.
	Compose,

	/// Symbols, types and schemas are checked for collisions.
	Validate,

	/// The model is rendered through the typed renderer.
	Render,

	/// The rendered bytes are compared with the source.
	Diff,

	/// A changed commit is handed to the write stage.
	Commit,

	/// A dry run observed the diff without writing.
	Check,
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

use crate::TypeScript::Machine::Contract::Commit::Struct as Commit;
use crate::TypeScript::Machine::Entry::Read::Fn as Read;
