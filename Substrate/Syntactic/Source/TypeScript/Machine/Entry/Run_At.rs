//! # Syntactic::TypeScript::Machine::Entry::Run_At: Run_At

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

use crate::TypeScript::Machine::Struct as Machine;
use crate::TypeScript::Model as Model;
use crate::TypeScript::Validate as Validate;

/// Read, compose, validate, render, diff and type-check one module as if it
/// were written at `At`.
///
/// # Errors
///
/// Returns the first read, collision, render, round-trip or tsrs type-check
/// refusal.
pub fn Fn(
	Source:&str,

	Patches:&[(String, Model::Value::Enum)],

	At:&Path,
) -> Result<String, String> {
	let mut Machine = Machine::Read(Source)?;

	for (Name, Value) in Patches {
		Machine.Compose(Name, Value.clone())?;
	}

	Machine.Validate()?;

	Machine.Render()?;

	Machine.Diff()?;

	Validate::Gate::Fn("generated TypeScript", &Machine.Output, At)?;

	Ok(Machine.Output)
}
