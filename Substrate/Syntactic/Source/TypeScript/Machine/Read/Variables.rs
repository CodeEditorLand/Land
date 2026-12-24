//! # Syntactic::TypeScript::Machine::Read::Variables: Variables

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

use crate::TypeScript::Machine::Read::Expression_Kind::Fn as Expression_Kind;
use crate::TypeScript::Machine::Read::Push::Fn as Push;
use crate::TypeScript::Model as Model;

/// Collect every declarator of one variable declaration.
pub(in crate::TypeScript::Machine) fn Fn(Decl:&VariableDeclaration<'_>, Model:&mut Model::Source::Struct) {
	for Each in &Decl.declarations {
		let Some(ID) = Each.id.get_identifier_name() else {
			continue;
		};

		let Name = ID.to_string();

		let Kind = match &Each.init {
			Some(Init) => Expression_Kind(Init),

			None => Model::Declare::Kind::Enum::Const,
		};

		let Kind = match Name.ends_with("Diagram") {
			true => Model::Declare::Kind::Enum::Diagram,

			false => Kind,
		};

		Push(Model, &Name, Kind);
	}
}
