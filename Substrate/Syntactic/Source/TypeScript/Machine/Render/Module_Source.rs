//! # Syntactic::TypeScript::Machine::Render::Module_Source: Module_Source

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

use crate::TypeScript::Machine::Render::Declaration_Source::Fn as Declaration_Source;
use crate::TypeScript::Machine::Entry::Module::Fn as Module;
use crate::TypeScript::Machine::Read::Declaration::Fn as Declaration;
use crate::TypeScript::Model as Model;

/// Build the parse skeleton source for one generated module.
pub(in crate::TypeScript::Machine) fn Fn(Module:&Model::Module::Struct) -> Result<String, String> {
	let mut Text = String::new();

	let mut Previous = false;

	for Each in &Module.Sections {
		match Each {
			Model::Module::Struct::Section::Enum::Text(Value) => {
				Text.push_str(Value);

				Previous = false;
			},

			Model::Module::Struct::Section::Enum::Declaration(Declaration) => {
				if Previous {
					Text.push_str("\n\n");
				}

				Text.push_str(&Declaration_Source(Declaration)?);

				Previous = true;
			},

			Model::Module::Struct::Section::Enum::Type(Declaration) => {
				if Previous {
					Text.push_str("\n\n");
				}

				if Declaration.Export {
					Text.push_str("export ");
				}

				match &Declaration.Alias {
					Some(_) => {
						Text.push_str("type ");

						Text.push_str(&Declaration.Name);

						Text.push_str(" = never;");
					},

					None => {
						Text.push_str("interface ");

						Text.push_str(&Declaration.Name);

						Text.push_str(" {}");
					},
				}

				Previous = true;
			},

			Model::Module::Struct::Section::Enum::Import(Import) => {
				if Previous {
					Text.push_str("\n\n");
				}

				Text.push_str("import ");

				if Import.Type_Only {
					Text.push_str("type ");
				}

				Text.push_str("{ ");

				Text.push_str(&Import.Names.join(", "));

				Text.push_str(" } from \"");

				Text.push_str(&Import.From);

				Text.push_str("\";");

				Previous = true;
			},
		}
	}

	Ok(Text)
}
