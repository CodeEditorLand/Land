//! # Syntactic::TypeScript::Machine::Read::Collect: Collect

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

use crate::TypeScript::Machine::Read::Declaration::Fn as Declaration;
use crate::TypeScript::Machine::Read::Expression_Kind::Fn as Expression_Kind;
use crate::TypeScript::Machine::Read::Push::Fn as Push;
use crate::TypeScript::Model as Model;

/// Collect the declarations and imports of one parsed module.
pub(in crate::TypeScript::Machine) fn Fn(Program:&Program<'_>, Model:&mut Model::Source::Struct) {
	for Each in &Program.body {
		match Each {
			Statement::ImportDeclaration(One) => {
				Model.Imports.push(Model::Declare::Import::Struct {
					From:One
						.source
						.value
						.as_str()
						.unwrap_or_default()
						.to_string(),
				});
			},

			Statement::ExportDeclaration(One) => {
				Declaration(&One.declaration, Model);
			},

			Statement::ExportDefaultDeclaration(One) => {
				if let Some(Expression) = One.declaration.as_expression() {
					Push(Model, "default", Expression_Kind(Expression));
				}
			},

			Other => {
				if let Some(Decl) = Other.as_declaration() {
					Declaration(Decl, Model);
				}
			},
		}
	}
}
