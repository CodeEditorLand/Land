//! # Syntactic::TypeScript::Machine::Apply::Validate_Module: Validate_Module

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

use crate::TypeScript::Machine::Entry::Module::Fn as Module;
use crate::TypeScript::Machine::Read::Declaration::Fn as Declaration;
use crate::TypeScript::Model as Model;

/// Parse a rendered module and refuse a diagnostic, a duplicate declaration
/// name or a malformed interface member.
pub(in crate::TypeScript::Machine) fn Fn(Text:&str, Module:&Model::Module::Struct) -> Result<(), String> {
	let Allocator = Allocator::default();

	let Parsed = crate::TypeScript::Parse::Fn::Fn(&Allocator, Text, SourceType::ts());

	if !Parsed.diagnostics.is_empty() {
		let Messages = Parsed
			.diagnostics
			.iter()
			.map(|Each| Each.to_string())
			.collect::<Vec<_>>()
			.join("; ");

		return Err(format!("generated TypeScript does not parse: {Messages}"));
	}

	let mut Names:BTreeSet<String> = BTreeSet::new();

	for Each in &Module.Sections {
		match Each {
			Model::Module::Struct::Section::Enum::Declaration(Declaration) => {
				if !Names.insert(Declaration.Name.clone()) {
					return Err(format!(
						"duplicate generated declaration `{}`",
						Declaration.Name
					));
				}

				Declaration.Value.Check(&Declaration.Name)?;
			},

			Model::Module::Struct::Section::Enum::Type(Declaration) => {
				if !Names.insert(Declaration.Name.clone()) {
					return Err(format!(
						"duplicate generated declaration `{}`",
						Declaration.Name
					));
				}

				if Declaration.Alias.is_none() {
					let mut Members:BTreeSet<&str> = BTreeSet::new();

					for Member in &Declaration.Members {
						if !Members.insert(Member.Name.as_str()) {
							return Err(format!(
								"duplicate interface member `{}` in `{}`",
								Member.Name, Declaration.Name
							));
						}
					}
				}
			},

			Model::Module::Struct::Section::Enum::Text(_) | Model::Module::Struct::Section::Enum::Import(_) => {},
		}
	}

	Ok(())
}
