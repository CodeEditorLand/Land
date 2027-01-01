//! # Syntactic::TypeScript::Machine::Build::Matches: Matches

/// Whether one rendered expression carries the expected value: the
/// `AsConst`/`Satisfies` wrappers and containers are matched structurally, a
/// `Raw` value by its canonical OXC rendering, a reference and a generic call
/// by their shape, and the type tail by text.
pub(in crate::TypeScript::Machine) fn Fn(
	Expected: &Model::Value::ModelValueEnum,

	Actual: &Expression<'_>,

	Output: &str,

	Allocator: &Allocator,
) -> bool {
	if let Expression::ParenthesizedExpression(One) = Actual {
		return Fn(Expected, &One.expression, Output, Allocator);
	}

	match Expected {
		Model::Value::ModelValueEnum::Satisfies(Inner, Tail) => {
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

		Model::Value::ModelValueEnum::AsConst(Inner) => {
			let Expression::TSAsExpression(One) = Actual else {
				return false;
			};

			Is_Const(&One.type_annotation)
				&& Fn(Inner, &One.expression, Output, Allocator)
		},

		Model::Value::ModelValueEnum::Raw(Text) => {
			Raw_Matches(Text, Actual, Output)
		},

		Model::Value::ModelValueEnum::Object(Members)
		| Model::Value::ModelValueEnum::Object_Compact(Members)
		| Model::Value::ModelValueEnum::Object_Spaced(Members)
		| Model::Value::ModelValueEnum::InlineObject(Members)
		| Model::Value::ModelValueEnum::InlineObject_Optional(Members) => {
			Object_Matches(Members, Actual, Output, Allocator)
		},

		Model::Value::ModelValueEnum::Array(Items)
		| Model::Value::ModelValueEnum::Array_Inline(Items)
		| Model::Value::ModelValueEnum::InlineArray(Items) => {
			Array_Matches(Items, Actual, Output, Allocator)
		},

		Model::Value::ModelValueEnum::Call { Name, Generic, Args } => {
			Call_Matches(Name, Generic, Args, Actual, Output, Allocator)
		},

		Model::Value::ModelValueEnum::Reference(Name) => {
			matches!(Actual, Expression::Identifier(One) if One.name.as_str() == Name.as_str())
		},

		Model::Value::ModelValueEnum::Union(_) => false,

		Other => {
			From_Expression(Actual, Allocator)
				.map(|Read| &Read == Other)
				.unwrap_or(false)
		},
	}
}

/// Whether a raw expression text denotes the actual expression: both render
/// through the same OXC codegen, so spacing and quoting normalize identically.
fn Raw_Matches(Text: &str, Actual: &Expression<'_>, Output: &str) -> bool {
	let Span = Actual.span();

	let Some(Actual_Text) = Output.get(Span.start as usize..Span.end as usize)
	else {
		return false;
	};

	match Value_Text(&Model::Value::ModelValueEnum::Raw(Text.to_string())) {
		Ok(Expected_Text) => Expected_Text.trim() == Actual_Text.trim(),

		Err(_) => false,
	}
}

/// Match one expected object's members, in order, against the actual object.
fn Object_Matches(
	Members: &[(String, Model::Value::ModelValueEnum)],

	Actual: &Expression<'_>,

	Output: &str,

	Allocator: &Allocator,
) -> bool {
	let Expression::ObjectExpression(One) = Actual else {
		return false;
	};

	if One.properties.len() != Members.len() {
		return false;
	}

	for ((Key, Value), Each) in Members.iter().zip(One.properties.iter()) {
		let ObjectPropertyKind::ObjectProperty(Property) = Each else {
			return false;
		};

		if !(match (
			&Property.key,
			Key.strip_prefix('[').and_then(|Each| Each.strip_suffix(']')),
		) {
			(PropertyKey::Identifier(ID), Some(Inner)) => {
				ID.name.as_str() == Inner
			},

			(PropertyKey::StaticIdentifier(ID), None) => {
				ID.name.as_str() == Key.as_str()
			},

			(PropertyKey::StaticStringLiteral(Text), _) => {
				Text.value.as_str() == Some(Key.as_str())
			},

			_ => false,
		}) || !Fn(Value, &Property.value, Output, Allocator)
		{
			return false;
		}
	}

	true
}

/// Match one expected array's items, in order, against the actual array.
fn Array_Matches(
	Items: &[Model::Value::ModelValueEnum],

	Actual: &Expression<'_>,

	Output: &str,

	Allocator: &Allocator,
) -> bool {
	let Expression::ArrayExpression(One) = Actual else {
		return false;
	};

	if One.elements.len() != Items.len() {
		return false;
	}

	for (Item, Each) in Items.iter().zip(One.elements.iter()) {
		let Some(Element) = Each.as_expression() else {
			return false;
		};

		if !Fn(Item, Element, Output, Allocator) {
			return false;
		}
	}

	true
}

/// Match one expected generic call against the actual call expression.
fn Call_Matches(
	Name: &str,

	Generic: &[String],

	Args: &[Model::Value::ModelValueEnum],

	Actual: &Expression<'_>,

	Output: &str,

	Allocator: &Allocator,
) -> bool {
	let Expression::CallExpression(One) = Actual else {
		return false;
	};

	if One.optional {
		return false;
	}

	let Expression::Identifier(Callee) = One.callee.without_parentheses()
	else {
		return false;
	};

	if Callee.name.as_str() != Name {
		return false;
	}

	let Actual_Generic: Vec<&str> = match &One.type_arguments {
		Some(Arguments) => {
			let mut Out = Vec::new();

			for Each in &Arguments.params {
				let Span = Each.span();

				let Some(Text) =
					Output.get(Span.start as usize..Span.end as usize)
				else {
					return false;
				};

				Out.push(Text);
			}

			Out
		},

		None => Vec::new(),
	};

	if Actual_Generic.len() != Generic.len() {
		return false;
	}

	for (Expected, Actual) in Generic.iter().zip(Actual_Generic.iter()) {
		if Squash(Expected) != Squash(Actual) {
			return false;
		}
	}

	if One.arguments.len() != Args.len() {
		return false;
	}

	for (Arg, Each) in Args.iter().zip(One.arguments.iter()) {
		let Some(Argument) = Each.as_expression() else {
			return false;
		};

		if !Fn(Arg, Argument, Output, Allocator) {
			return false;
		}
	}

	true
}

/// One type text without whitespace, so authored and codegen spacing agree.
fn Squash(Text: &str) -> String {
	Text.chars().filter(|Each| !Each.is_whitespace()).collect()
}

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

use crate::TypeScript::{
	Machine::{
		Convert::{
			From_Expression::Fn as From_Expression,
			Is_Const::Fn as Is_Const,
		},
		Render::{Type_Text::Fn as Type_Text, Value_Text::Fn as Value_Text},
	},
	Model,
};
