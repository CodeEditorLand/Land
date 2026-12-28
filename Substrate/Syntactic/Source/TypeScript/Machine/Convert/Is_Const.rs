//! # Syntactic::TypeScript::Machine::Convert::Is_Const: Is_Const

/// Whether one parsed type is the `const` assertion type.
pub(in crate::TypeScript::Machine) fn Fn(Type:&TSType<'_>) -> bool {

	match Type {
		TSType::TSTypeReference(Ref) => {
			Ref.type_arguments.is_none()

				&& matches!(
					&Ref.type_name,

					TSTypeName::IdentifierReference(ID)
						if ID.name.as_str() == "const"
				)
		},

		_ => false,
	}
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
