//! # Syntactic::TypeScript::Machine::Build::Matches: Matches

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

use crate::TypeScript::Machine::Render::Type_Text::Fn as Type_Text;
use crate::TypeScript::Machine::Entry::Read::Fn as Read;
use crate::TypeScript::Machine::Convert::From_Expression::Fn as From_Expression;
use crate::TypeScript::Machine::Convert::Is_Const::Fn as Is_Const;
use crate::TypeScript::Model as Model;

/// Whether one rendered expression carries the expected value, checking the
/// `AsConst`/`Satisfies` wrappers structurally and the type tail by text.
pub(in crate::TypeScript::Machine) fn Fn(
	Expected:&Model::Value::Enum,

	Actual:&Expression<'_>,

	Output:&str,

	Allocator:&Allocator,
) -> bool {
	if let Expression::ParenthesizedExpression(One) = Actual {
		return Fn(Expected, &One.expression, Output, Allocator);
	}

	match Expected {
		Model::Value::Enum::Satisfies(Inner, Tail) => {
			let Expression::TSSatisfiesExpression(One) = Actual else {
				return false;
			};

			if !Fn(Inner, &One.expression, Output, Allocator) {
				return false;
			}

			match Type_Text(Tail, Allocator) {
				Ok(Text) => {
					let Span = One.type_annotation.span();

					Output.get(Span.start as usize..Span.end as usize)
						== Some(Text.as_str())
				},

				Err(_) => false,
			}
		},

		Model::Value::Enum::AsConst(Inner) => {
			let Expression::TSAsExpression(One) = Actual else {
				return false;
			};

			Is_Const(&One.type_annotation)
				&& Fn(Inner, &One.expression, Output, Allocator)
		},

		Other => {
			From_Expression(Actual).map(|Read| &Read == Other).unwrap_or(false)
		},
	}
}
