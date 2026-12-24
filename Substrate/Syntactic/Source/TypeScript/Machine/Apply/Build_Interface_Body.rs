//! # Syntactic::TypeScript::Machine::Apply::Build_Interface_Body: Build_Interface_Body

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
use crate::TypeScript::Model as Model;

/// Build the OXC interface body for one typed declaration.
pub(in crate::TypeScript::Machine) fn Fn<'a>(
	Members:&[Model::Declare::Type_Member::Struct],

	Allocator:&'a Allocator,
) -> Result<oxc_allocator::Box<'a, TSInterfaceBody<'a>>, String> {
	let Builder = AstBuilder::new(Allocator);

	let mut Body:oxc_allocator::Vec<'a, TSSignature<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	for Member in Members {
		let Type = Build_Type(&Member.Type, Allocator)?;

		let Annotation = TSTypeAnnotation::boxed(SPAN, Type, &Builder);

		let Key = PropertyKey::new_static_identifier(
			SPAN,
			Allocator.alloc_str(&Member.Name),
			&Builder,
		);

		Body.push(TSSignature::new_ts_property_signature(
			SPAN,
			Member.Optional,
			false,
			Key,
			Some(Annotation),
			&Builder,
		));
	}

	Ok(TSInterfaceBody::boxed(SPAN, Body, &Builder))
}
