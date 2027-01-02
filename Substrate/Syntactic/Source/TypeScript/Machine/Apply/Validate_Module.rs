//! # Syntactic::TypeScript::Machine::Apply::Validate_Module: Validate_Module

/// Parse a rendered module and refuse a diagnostic, a duplicate declaration
/// name or a malformed interface member.
pub(in crate::TypeScript::Machine) fn Fn(
	Text: &str,

	Module: &Model::Module::ModelModule,
) -> Result<(), String> {
	let Allocator = Allocator::default();

	let Parsed =
		crate::TypeScript::Parse::Fn::Fn(&Allocator, Text, SourceType::ts());

	if !Parsed.diagnostics.is_empty() {
		let Messages = Parsed
			.diagnostics
			.iter()
			.map(|Each| Each.to_string())
			.collect::<Vec<_>>()
			.join("; ");

		return Err(format!("generated TypeScript does not parse: {Messages}"));
	}

	let mut Names: BBTreeSet<String> = BBTreeSet::new();

	for Each in &Module.Body.Sections {
		match Each {
			Model::Module::Section::ModuleSection::Declaration(Declaration) => {
				if !Names.insert(Declaration.Body.Name.clone()) {
					return Err(format!(
						"duplicate generated declaration `{}`",
						Declaration.Body.Name
					));
				}

				Declaration.Body.Value.Check(&Declaration.Body.Name)?;
			},

			Model::Module::Section::ModuleSection::Type(Declaration) => {
				if !Names.insert(Declaration.Body.Name.clone()) {
					return Err(format!(
						"duplicate generated declaration `{}`",
						Declaration.Body.Name
					));
				}

				if Declaration.Body.Alias.is_none() {
					let mut Members: BBTreeSet<&str> = BBTreeSet::new();

					for Member in &Declaration.Body.Members {
						if !Members.insert(Member.Body.Name.as_str()) {
							return Err(format!(
								"duplicate interface member `{}` in `{}`",
								Member.Body.Name, Declaration.Body.Name
							));
						}
					}
				}
			},

			Model::Module::Section::ModuleSection::Text(_)
			| Model::Module::Section::ModuleSection::Import(_)
			| Model::Module::Section::ModuleSection::Export_All(_)
			| Model::Module::Section::ModuleSection::Export_Types(_) => {},

			Model::Module::Section::ModuleSection::Ambient(Declaration) => {
				if !Names.insert(Declaration.Name.clone()) {
					return Err(format!(
						"duplicate generated declaration `{}`",
						Declaration.Name
					));
				}
			},

			Model::Module::Section::ModuleSection::Arrow(Declaration) => {
				if !Names.insert(Declaration.Name.clone()) {
					return Err(format!(
						"duplicate generated declaration `{}`",
						Declaration.Name
					));
				}
			},
		}
	}

	Ok(())
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;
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
	Machine::{
		Entry::Module::Fn as Module,
		Read::Declaration::Fn as Declaration,
	},
	Model,
};
