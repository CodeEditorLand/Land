//! # Syntactic::TypeScript::Machine::Render::Type_Text: Type_Text

/// Render one model type tail through OXC and return its text.
pub(in crate::TypeScript::Machine) fn Fn(
	Type:&Model::Type::Enum,

	Allocator:&Allocator,
) -> Result<String, String> {
	let Built = Build_Type(Type, Allocator)?;

	let mut Parsed =
		crate::TypeScript::Parse::Fn::Fn(Allocator, "type __Tail = 0;", SourceType::ts());

	for Each in &mut Parsed.program.body {
		if let Statement::TSTypeAliasDeclaration(Decl) = Each {
			Decl.type_annotation = Built;

			break;
		}
	}

	let Code = Render_Program(&Parsed.program);

	let Body = Code.strip_prefix("type __Tail = ").unwrap_or(&Code);

	let Body = Body.trim_end();

	let Body = Body.strip_suffix(';').unwrap_or(Body);

	Ok(Body.to_string())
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

use crate::TypeScript::Machine::Build::Build_Type::Fn as Build_Type;
use crate::TypeScript::Machine::Render::Render_Program::Fn as Render_Program;
use crate::TypeScript::Model as Model;
