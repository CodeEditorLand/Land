//! # Syntactic::TypeScript::Read::Record: Record

/// Record one declaration, whatever kind it is.
pub(in crate::TypeScript) fn Fn(One:&Declaration<'_>, Into:&mut Vec<Summary::Item::Struct>) {
	match One {
		Declaration::FunctionDeclaration(Each) => {
			if let Some(ID) = &Each.id {
				Push(Into, "function", ID.name.to_string());
			}
		},

		Declaration::ClassDeclaration(Each) => {
			if let Some(ID) = &Each.id {
				Push(Into, "class", ID.name.to_string());
			}
		},

		Declaration::VariableDeclaration(Each) => {
			for One in &Each.declarations {
				if let Some(ID) = One.id.get_identifier_name() {
					Push(Into, "variable", ID.to_string());
				}
			}
		},

		Declaration::TSTypeAliasDeclaration(Each) => {
			Push(Into, "type", Each.id.name.to_string());
		},

		Declaration::TSInterfaceDeclaration(Each) => {
			Push(Into, "interface", Each.id.name.to_string());
		},

		Declaration::TSEnumDeclaration(Each) => {
			Push(Into, "enum", Each.id.name.to_string());
		},

		_ => {},
	}
}

use oxc_allocator::Allocator;
use oxc_ast::ast::{Declaration, Statement};
use oxc_span::SourceType as OxcSourceType;

use crate::TypeScript::Read::Push::Fn as Push;
use crate::Summary as Summary;
