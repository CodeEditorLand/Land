//! # Syntactic::TypeScript::Machine::Apply::Apply_Declaration: Apply_Declaration

/// Apply one generated declaration's typed value/type to its parsed AST node.
pub(in crate::TypeScript::Machine) fn Fn<'a>(
	Program:&mut Program<'a>,

	Declaration:&Model::Declare::Patch::Struct,

	Allocator:&'a Allocator,
) -> Result<(), String> {
	for Each in &mut Program.body {
		match Each {
			Statement::VariableDeclaration(Decl) => {
				if Apply_Variable(&mut **Decl, Declaration, Allocator)? {
					return Ok(());
				}
			},

			Statement::ExportDeclaration(One) => {
				match &mut One.declaration {
					OxcDeclaration::VariableDeclaration(Decl) => {
						if Apply_Variable(&mut **Decl, Declaration, Allocator)?
						{
							return Ok(());
						}
					},

					OxcDeclaration::TSTypeAliasDeclaration(Decl) => {
						if Decl.id.name.as_str() == Declaration.Name.as_str() {
							Apply_Type_Alias(
								&mut **Decl,
								Declaration,
								Allocator,
							)?;

							return Ok(());
						}
					},

					OxcDeclaration::TSInterfaceDeclaration(Decl) => {
						if Decl.id.name.as_str() == Declaration.Name.as_str() {
							return Ok(());
						}
					},

					_ => {},
				}
			},

			Statement::TSTypeAliasDeclaration(Decl) => {
				if Decl.id.name.as_str() == Declaration.Name.as_str() {
					Apply_Type_Alias(&mut **Decl, Declaration, Allocator)?;

					return Ok(());
				}
			},

			Statement::TSInterfaceDeclaration(Decl) => {
				if Decl.id.name.as_str() == Declaration.Name.as_str() {
					return Ok(());
				}
			},

			_ => {},
		}
	}

	Err(format!(
		"TypeScript machine: rendered module has no declaration `{}`",
		Declaration.Name
	))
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

use crate::TypeScript::Machine::Apply::Apply_Variable::Fn as Apply_Variable;
use crate::TypeScript::Machine::Apply::Apply_Type_Alias::Fn as Apply_Type_Alias;
use crate::TypeScript::Machine::Read::Declaration::Fn as Declaration;
use crate::TypeScript::Model as Model;
