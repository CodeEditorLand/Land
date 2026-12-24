//! # Syntactic::TypeScript::Machine::Build::Build_Object: Build_Object

/// Build the OXC object expression for one model object.
pub(in crate::TypeScript::Machine) fn Fn<'a>(
	Members:&[(String, Model::Value::Enum)],

	Identifier_Keys:bool,

	Allocator:&'a Allocator,
) -> Result<Expression<'a>, String> {
	let Builder = AstBuilder::new(Allocator);

	let mut Properties:oxc_allocator::Vec<'a, ObjectPropertyKind<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	for (Key, Item) in Members {
		let Key = match Identifier_Keys {
			true => {
				match Key
					.strip_prefix('[')
					.and_then(|Each| Each.strip_suffix(']'))
				{
					Some(Inner) => {
						PropertyKey::from(Expression::new_identifier(
							SPAN,
							Allocator.alloc_str(Inner),
							&Builder,
						))
					},

					None => {
						PropertyKey::new_static_identifier(
							SPAN,
							Allocator.alloc_str(Key),
							&Builder,
						)
					},
				}
			},

			false => {
				PropertyKey::new_static_string_literal(
					SPAN,
					Allocator.alloc_str(Key),
					None,
					&Builder,
				)
			},
		};

		let Item = Build(Item, Allocator)?;

		Properties.push(ObjectPropertyKind::new_object_property(
			SPAN, Key, Item, false, &Builder,
		));
	}

	Ok(Expression::new_object_expression(SPAN, Properties, &Builder))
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

use crate::TypeScript::Machine::Build::Build::Fn as Build;
use crate::TypeScript::Model as Model;
