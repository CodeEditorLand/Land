//! # Syntactic::TypeScript::Machine::Apply::Apply_Type_Alias: Apply_Type_Alias

/// Apply one generated type alias to a parsed alias declaration.
pub(in crate::TypeScript::Machine) fn Fn<'a>(
	Decl:&mut TSTypeAliasDeclaration<'a>,

	Declaration:&Model::Declare::Patch::Struct,

	Allocator:&'a Allocator,
) -> Result<(), String> {
	Decl.type_annotation = match &Declaration.Type {
		Some(Type) => Parse_Type(Type, Allocator)?,

		None => Build_Type_Value(&Declaration.Value, Allocator)?,
	};

	Ok(())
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

use crate::TypeScript::Machine::Build::Parse_Type::Fn as Parse_Type;
use crate::TypeScript::Machine::Build::Build_Type_Value::Fn as Build_Type_Value;
use crate::TypeScript::Machine::Read::Declaration::Fn as Declaration;
use crate::TypeScript::Model as Model;
