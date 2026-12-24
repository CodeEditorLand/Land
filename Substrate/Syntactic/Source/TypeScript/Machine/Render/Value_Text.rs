//! # Syntactic::TypeScript::Machine::Render::Value_Text: Value_Text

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

use crate::TypeScript::Machine::Render::Render_Stub::Fn as Render_Stub;
use crate::TypeScript::Model as Model;

/// Render one value expression as text through a parsed stub program.
pub(in crate::TypeScript::Machine) fn Fn(Value:&Model::Value::Enum) -> Result<String, String> {
	let Code = Render_Stub("const __Value = 0;", Value)?;

	Ok(Code
		.strip_prefix("const __Value = ")
		.and_then(|Each| Each.strip_suffix(";\n"))
		.unwrap_or(&Code)
		.to_string())
}
