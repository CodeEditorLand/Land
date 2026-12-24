//! # Syntactic::TypeScript::Machine::Apply::Replace: Replace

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

use crate::TypeScript::Machine::Render::Value_Text::Fn as Value_Text;
use crate::TypeScript::Machine::Read::Find_Initializer::Fn as Find_Initializer;
use crate::TypeScript::Model as Model;

/// Replace one declaration's initialiser at its parsed span.
pub(in crate::TypeScript::Machine) fn Fn(
	Source:&str,

	Name:&str,

	Value:&Model::Value::Enum,
) -> Result<String, String> {
	let Allocator = Allocator::default();

	let Parsed = crate::TypeScript::Parse::Fn::Fn(&Allocator, Source, SourceType::ts());

	if !Parsed.diagnostics.is_empty() {
		let Messages = Parsed
			.diagnostics
			.iter()
			.map(|Each| Each.to_string())
			.collect::<Vec<_>>()
			.join("; ");

		return Err(format!("TypeScript source does not parse: {Messages}"));
	}

	let Span = Find_Initializer(&Parsed.program, Name)
		.map(|Each| Each.span())
		.ok_or_else(|| {
			format!(
				"TypeScript machine: source has no initializer for `{Name}`"
			)
		})?;

	let Rendered = Value_Text(Value)?;

	let mut Out = String::with_capacity(Source.len() + Rendered.len());

	Out.push_str(&Source[..Span.start as usize]);

	Out.push_str(&Rendered);

	Out.push_str(&Source[Span.end as usize..]);

	Ok(Out)
}
