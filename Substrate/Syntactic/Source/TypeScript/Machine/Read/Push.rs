//! # Syntactic::TypeScript::Machine::Read::Push: Push

/// Push one declaration entry.
pub(in crate::TypeScript::Machine) fn Fn(
	Model: &mut Model::Source::ModelSourceRow,

	Name: &str,

	Kind: Model::Declare::Kind::DeclareKindEnum,

	Type: Option<String>,
) {
	Model.Body.Declarations.push(Model::Declare::Declaration::New(
		Model::Declare::Declaration::Body {
			Name: Name.to_string(),

			Kind,

			Type,
		},
	));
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
