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
use crate::TypeScript::Machine::Convert::From_Object::Fn as From_Object;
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
	match Expected {
		Model::Value::Enum::Satisfies(Inner, Tail) => {
			let Expression::TSSatisfiesExpression(One) = Actual else {
				return false;
			};

			if !Fn(Inner, &One.expression, Output, Allocator) {
				eprintln!("MATCHES DEBUG: Satisfies inner value mismatch");

				return false;
			}

			match Type_Text(Tail, Allocator) {
				Ok(Text) => {
					let Span = One.type_annotation.span();

					let Actual_Text =
						Output.get(Span.start as usize..Span.end as usize);

					if Actual_Text != Some(Text.as_str()) {
						eprintln!(
							"MATCHES DEBUG: expected tail {:?} actual {:?}",
							Text, Actual_Text
						);
					}

					Actual_Text == Some(Text.as_str())
				},

				Err(Cause) => {
					eprintln!("MATCHES DEBUG: Type_Text error: {Cause}");

					false
				},
			}
		},

		Model::Value::Enum::AsConst(Inner) => {
			let Expression::TSAsExpression(One) = Actual else {
				return false;
			};

			Is_Const(&One.type_annotation)
				&& Fn(Inner, &One.expression, Output, Allocator)
		},

		Model::Value::Enum::Object_Spaced(Expected) => {
			let Expression::ObjectExpression(One) = Actual else {
				return false;
			};

			match From_Object(One) {
				Some(Model::Value::Enum::Object(Actual)) => {
					if &Actual != Expected {
						eprintln!(
							"MATCHES DEBUG: object mismatch expected {} actual {}",
							Expected.len(),
							Actual.len()
						);

						for (Index, (Left, Right)) in
							Expected.iter().zip(Actual.iter()).enumerate()
						{
							if Left != Right {
								eprintln!(
									"MATCHES DEBUG: first diff at {Index}: expected {Left:?} actual {Right:?}"
								);

								break;
							}
						}
					}

					&Actual == Expected
				},

				Other => {
					eprintln!("MATCHES DEBUG: From_Object returned {Other:?}");

					false
				},
			}
		},

		Other => {
			From_Expression(Actual).map(|Read| &Read == Other).unwrap_or(false)
		},
	}
}
