//! # Syntax::TypeScript: a TypeScript file, read as a tree
//!
//! ## What this is
//!
//! OXC over one file - the same parser Rest compiles with - reduced to the
//! summary every consumer wants: declarations and import specifiers.
//!
//! ## Why it exists
//!
//! Rest could parse TypeScript and no one else could, so any other Element that
//! needed to know what a `.ts` file contains had to scan it by hand. This is
//! that capability in the place every Element can reach.
//!
//! ## What it refuses
//!
//! - A file with parse errors: a summary of a broken file is a summary of OXC's
//!   error recovery, and callers cannot tell the difference.
//! - A silent `.tsx` fallback: the second attempt is explicit in the code, so a
//!   file that only parses as JSX is visible rather than quietly reinterpreted.

use FactoryMacro::T;
use oxc_allocator::Allocator;
use oxc_ast::ast::{Declaration, Statement};
use oxc_parser::Parser;
use oxc_span::SourceType;

use crate::{Fault, Summary};

/// Parse one TypeScript or JavaScript file.
pub fn Fn(Text:&str) -> Result<Summary::Type, Fault> {
	// `ts()` first: it reads `<T>value` as a type assertion. A file that fails
	// there may be JSX, where `<T>` opens an element - so the second attempt is
	// deliberate and named, not a fallback hidden in a loop.
	let Parsed = {
		let Allocator = Allocator::default();

		let First = Parser::new(&Allocator, Text, SourceType::ts()).parse();

		if !First.diagnostics.has_errors() {
			Collect(&First.program.body, Text)
		} else {
			let Allocator = Allocator::default();

			let Second =
				Parser::new(&Allocator, Text, SourceType::tsx()).parse();

			if Second.diagnostics.has_errors() {
				return Err(Fault::Parse(format!(
					"{} diagnostic(s), first: {:?}",
					Second.diagnostics.len(),
					Second
						.diagnostics
						.iter()
						.next()
						.map(|Each| Each.message.to_string())
				)));
			}

			Collect(&Second.program.body, Text)
		}
	};

	Ok(Parsed)
}

/// Reduce a program body to declarations and imports.
fn Collect(Body:&[Statement<'_>], Text:&str) -> Summary::Type {
	let mut Items:Vec<Summary::Item> = Vec::new();

	let mut Imports:Vec<String> = Vec::new();

	for Each in Body {
		match Each {
			Statement::ImportDeclaration(One) => {
				Imports.push(
					T!(One.source.value.as_str() |> Default |> Genic),
				);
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

	Summary::Type::New("TypeScript", Items, Imports, Text.len())
}

/// Record one declaration, whatever kind it is.
fn Record(One:&Declaration<'_>, Into:&mut Vec<Summary::Item>) {
	match One {
		Declaration::FunctionDeclaration(Each) => {
			if let Some(Id) = &Each.id {
				Push(Into, "function", Id.name.to_string());
			}
		},

		Declaration::ClassDeclaration(Each) => {
			if let Some(Id) = &Each.id {
				Push(Into, "class", Id.name.to_string());
			}
		},

		Declaration::VariableDeclaration(Each) => {
			for One in &Each.declarations {
				if let Some(Id) = One.id.get_identifier_name() {
					Push(Into, "variable", Id.to_string());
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

/// Record one item.
fn Push(Into:&mut Vec<Summary::Item>, Kind:&str, Name:String) {
	Into.push(Summary::Item { Kind:Kind.to_string(), Name });
}
