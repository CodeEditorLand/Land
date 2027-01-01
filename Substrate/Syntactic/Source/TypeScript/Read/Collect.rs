//! # Syntactic::TypeScript::Read::Collect: Collect

/// Reduce a program body to declarations and imports.
pub(in crate::TypeScript) fn Fn(
	Body: &[Statement<'_>],

	Text: &str,
) -> Summary::Type::SyntacticSummaryRow {
	let mut Items: Vec<Summary::Item::SummaryItemRow> = Vec::new();

	let mut Imports: Vec<String> = Vec::new();

	for Each in Body {
		match Each {
			Statement::ImportDeclaration(One) => {
				Imports.push(S!(One.source.value.as_str() |> Default |> Genic));
			},

			// `export function foo() {}` is an `ExportDeclaration` - a wrapper
			// around one `Declaration` - and NOT an `ExportNamedDeclaration`,
			// which carries specifiers only (`export { a }`). Reading the enum
			// is what settled this; guessing produced two wrong answers.
			Statement::ExportDeclaration(One) => {
				Record(&One.declaration, &mut Items);
			},

			Other => {
				if let Some(Decl) = Other.as_declaration() {
					Record(Decl, &mut Items);
				}
			},
		}
	}

	Summary::Type::New::Fn("TypeScript", Items, Imports, Text.len())
}

use oxc_allocator::Allocator;
use oxc_ast::ast::{Declaration, Statement};
use oxc_span::SourceType as OxcSourceType;

use crate::{Summary, TypeScript::Read::Record::Fn as Record};
