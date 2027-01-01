//! # Syntactic::TypeScript::Machine::Read::Declaration: Declaration

/// Collect one declaration.
pub(in crate::TypeScript::Machine) fn Fn(
	One:&OxcDeclaration<'_>,

	Model:&mut Model::Source::ModelSourceRow,

	Source:&str,
) {

	match One {
		OxcDeclaration::VariableDeclaration(Decl) => {
			Variables(Decl, Model, Source);
		},

		OxcDeclaration::TSInterfaceDeclaration(Decl) => {
			Push(
				Model,

				&Decl.id.name.to_string(),

				Model::Declare::Kind::DeclareKindEnum::Interface,

				None,
			);
		},

		OxcDeclaration::TSTypeAliasDeclaration(Decl) => {
			Push(
				Model,

				&Decl.id.name.to_string(),

				Model::Declare::Kind::DeclareKindEnum::TypeAlias,

				None,
			);
		},

		OxcDeclaration::TSEnumDeclaration(Decl) => {
			Push(
				Model,

				&Decl.id.name.to_string(),

				Model::Declare::Kind::DeclareKindEnum::Enum,

				None,
			);
		},

		OxcDeclaration::FunctionDeclaration(Decl) => {
			if let Some(ID) = &Decl.id {
				Push(
					Model,

					&ID.name.to_string(),

					Model::Declare::Kind::DeclareKindEnum::Other,

					None,
				);
			}
		},

		OxcDeclaration::ClassDeclaration(Decl) => {
			if let Some(ID) = &Decl.id {
				Push(
					Model,

					&ID.name.to_string(),

					Model::Declare::Kind::DeclareKindEnum::Other,

					None,
				);
			}
		},

		_ => {},
	}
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

use crate::TypeScript::{
	Machine::Read::{Push::Fn as Push, Variables::Fn as Variables},
	Model,
};
