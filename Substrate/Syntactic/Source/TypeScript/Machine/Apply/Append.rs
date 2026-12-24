//! # Syntactic::TypeScript::Machine::Apply::Append: Append

/// Append one new declaration rendered through an OXC-parsed stub.
pub(in crate::TypeScript::Machine) fn Fn(
	Source:&str,

	Name:&str,

	Value:&Model::Value::Enum,
) -> Result<String, String> {
	let Stub = format!("export const {Name} = 0;");

	let Code = Render_Stub(&Stub, Value)?;

	let Declaration = Code.trim_end();

	Ok(format!("{}\n\n{Declaration}\n", Source.trim_end()))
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

use crate::TypeScript::Machine::Render::Render_Stub::Fn as Render_Stub;
use crate::TypeScript::Machine::Read::Declaration::Fn as Declaration;
use crate::TypeScript::Model as Model;
