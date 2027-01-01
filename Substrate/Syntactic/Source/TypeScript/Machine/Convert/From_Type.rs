//! # Syntactic::TypeScript::Machine::Convert::From_Type: From_Type

/// Read one parsed type tail back into a model type.
pub(in crate::TypeScript::Machine) fn Fn(
	Type: &TSType<'_>,
) -> Option<Model::Type::TypeScriptModelEnum> {
	match Type {
		TSType::TSTypeReference(Ref) => {
			let Name = match &Ref.type_name {
				TSTypeName::IdentifierReference(ID) => ID.name.to_string(),

				_ => return None,
			};

			match &Ref.type_arguments {
				Some(Arguments) => {
					let mut Params: Vec<Model::Type::TypeScriptModelEnum> =
						Vec::new();

					for Each in &Arguments.params {
						Params.push(Fn(Each)?);
					}

					Some(Model::Type::TypeScriptModelEnum::Generic(
						Name, Params,
					))
				},

				None => Some(Model::Type::TypeScriptModelEnum::Named(Name)),
			}
		},

		TSType::TSTypeOperatorType(Operator)
			if matches!(
				Operator.operator,
				TSTypeOperatorOperator::Readonly
			) =>
		{
			match &Operator.type_annotation {
				TSType::TSArrayType(Array) => {
					Some(Model::Type::TypeScriptModelEnum::ReadonlyArray(
						Box::new(Fn(&Array.element_type)?),
					))
				},

				_ => None,
			}
		},

		TSType::TSStringKeyword(_) => {
			Some(Model::Type::TypeScriptModelEnum::Named("string".to_string()))
		},

		TSType::TSNumberKeyword(_) => {
			Some(Model::Type::TypeScriptModelEnum::Named("number".to_string()))
		},

		TSType::TSBooleanKeyword(_) => {
			Some(Model::Type::TypeScriptModelEnum::Named("boolean".to_string()))
		},

		TSType::TSAnyKeyword(_) => {
			Some(Model::Type::TypeScriptModelEnum::Named("any".to_string()))
		},

		TSType::TSUnknownKeyword(_) => {
			Some(Model::Type::TypeScriptModelEnum::Named("unknown".to_string()))
		},

		TSType::TSNeverKeyword(_) => {
			Some(Model::Type::TypeScriptModelEnum::Named("never".to_string()))
		},

		TSType::TSVoidKeyword(_) => {
			Some(Model::Type::TypeScriptModelEnum::Named("void".to_string()))
		},

		TSType::TSNullKeyword(_) => {
			Some(Model::Type::TypeScriptModelEnum::Named("null".to_string()))
		},

		TSType::TSUndefinedKeyword(_) => {
			Some(Model::Type::TypeScriptModelEnum::Named(
				"undefined".to_string(),
			))
		},

		TSType::TSObjectKeyword(_) => {
			Some(Model::Type::TypeScriptModelEnum::Named("object".to_string()))
		},

		TSType::TSBigIntKeyword(_) => {
			Some(Model::Type::TypeScriptModelEnum::Named("bigint".to_string()))
		},

		TSType::TSSymbolKeyword(_) => {
			Some(Model::Type::TypeScriptModelEnum::Named("symbol".to_string()))
		},

		TSType::TSArrayType(Array) => {
			Some(Model::Type::TypeScriptModelEnum::Array(Box::new(Fn(
				&Array.element_type
			)?)))
		},

		TSType::TSTupleType(Tuple) => {
			let mut Elements: Vec<Model::Type::TypeScriptModelEnum> =
				Vec::new();

			for Each in &Tuple.element_types {
				Elements.push(Fn(Each.as_ts_type()?)?);
			}

			Some(Model::Type::TypeScriptModelEnum::Tuple(Elements))
		},

		TSType::TSUnionType(Union) => {
			let mut Types: Vec<Model::Type::TypeScriptModelEnum> = Vec::new();

			for Each in &Union.types {
				Types.push(Fn(Each)?);
			}

			Some(Model::Type::TypeScriptModelEnum::Union(Types))
		},

		TSType::TSLiteralType(Literal) => {
			match &Literal.literal {
				TSLiteral::StringLiteral(Text) => {
					Some(Model::Type::TypeScriptModelEnum::Literal(
						Text.value.as_str()?.to_string(),
					))
				},

				_ => None,
			}
		},

		_ => None,
	}
}

use std::path::Path;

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

use crate::TypeScript::Model;
