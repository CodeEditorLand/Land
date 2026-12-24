//! # Syntactic::TypeScript::Machine::Apply::Apply_Type_Decl: Apply_Type_Decl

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

use crate::TypeScript::Machine::Build::Build_Type::Fn as Build_Type;
use crate::TypeScript::Machine::Apply::Build_Interface_Body::Fn as Build_Interface_Body;
use crate::TypeScript::Machine::Read::Declaration::Fn as Declaration;
use crate::TypeScript::Model as Model;

/// Apply one typed `type` alias or interface declaration to its parsed AST
/// node.
pub(in crate::TypeScript::Machine) fn Fn<'a>(
	Program:&mut Program<'a>,

	Declaration:&Model::Declare::Type_Decl::Struct,

	Allocator:&'a Allocator,
) -> Result<(), String> {
	for Each in &mut Program.body {
		match Each {
			Statement::ExportDeclaration(One) => {
				match &mut One.declaration {
					OxcDeclaration::TSTypeAliasDeclaration(Decl)
						if Decl.id.name.as_str()
							== Declaration.Name.as_str() =>
					{
						if let Some(Alias) = &Declaration.Alias {
							Decl.type_annotation =
								Build_Type(Alias, Allocator)?;

							return Ok(());
						}
					},

					OxcDeclaration::TSInterfaceDeclaration(Decl)
						if Decl.id.name.as_str()
							== Declaration.Name.as_str() =>
					{
						if Declaration.Alias.is_none() {
							Decl.body = Build_Interface_Body(
								&Declaration.Members,
								Allocator,
							)?;

							return Ok(());
						}
					},

					_ => {},
				}
			},

			Statement::TSTypeAliasDeclaration(Decl)
				if Decl.id.name.as_str() == Declaration.Name.as_str() =>
			{
				if let Some(Alias) = &Declaration.Alias {
					Decl.type_annotation = Build_Type(Alias, Allocator)?;

					return Ok(());
				}
			},

			Statement::TSInterfaceDeclaration(Decl)
				if Decl.id.name.as_str() == Declaration.Name.as_str() =>
			{
				if Declaration.Alias.is_none() {
					Decl.body =
						Build_Interface_Body(&Declaration.Members, Allocator)?;

					return Ok(());
				}
			},

			_ => {},
		}
	}

	Err(format!(
		"TypeScript machine: rendered module has no type declaration `{}`",
		Declaration.Name
	))
}
