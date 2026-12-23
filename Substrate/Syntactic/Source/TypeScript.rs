//! # Syntactic::TypeScript: a TypeScript file, read as a tree
//!
//! ## Contract
//!
//! - OXC MUST parse one file into declarations and import specifiers; the
//!   `.tsx` second attempt MUST be explicit in code.
//! - A file with parse errors MUST be refused; no silent reinterpretation.
//! - Declares the TSrc children `Model` (the typed value/source inventory)
//!   and `Machine` (the Read -> Compose -> Validate -> Render -> Diff ->
//!   Commit state machine over OXC); `Fn` below remains the summary reader.
//!
//! ## Limits
//!
//! - One parser shared by every Element; no hand scan.
//! - `Fn` returns the summary shape; `Model`/`Machine` are the generation
//!   shape over the same OXC parser.

/// The typed TypeScript source model.
pub mod Model;

/// The TSrc source state machine over OXC.
pub mod Machine;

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

	Summary::Type::New("TypeScript", Items, Imports, Text.len())
}

/// Record one declaration, whatever kind it is.
fn Record(One:&Declaration<'_>, Into:&mut Vec<Summary::Item>) {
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

/// Record one item.
fn Push(Into:&mut Vec<Summary::Item>, Kind:&str, Name:String) {
	Into.push(Summary::Item { Kind:Kind.to_string(), Name });
}
