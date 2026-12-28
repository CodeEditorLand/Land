//! # Syntactic::TypeScript::Machine::Read::Initializer: Initializer

/// Find one named initialiser in one statement.
pub(in crate::TypeScript::Machine) fn Fn<'a, 'b>(
	Stmt:&'b Statement<'a>,

	Name:&str,
) -> Option<&'b Expression<'a>> {

	if Name == "default" {
		return match Stmt {
			Statement::ExportDefaultDeclaration(Export) => {
				Export.declaration.as_expression()
			},

			_ => None,
		};
	}

	let Decl = match Stmt {
		Statement::VariableDeclaration(Value) => Some(&**Value),

		Statement::ExportDeclaration(Export) => {
			match &Export.declaration {
				OxcDeclaration::VariableDeclaration(Value) => Some(&**Value),

				_ => None,
			}
		},

		_ => None,
	}?;

	for Each in &Decl.declarations {
		if let Some(ID) = Each.id.get_identifier_name() {
			if ID.to_string() == Name {
				return Each.init.as_ref();
			}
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
