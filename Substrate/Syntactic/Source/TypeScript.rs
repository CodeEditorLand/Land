//! # Syntactic::TypeScript: a TypeScript file, read as a tree
//!
//! ## Contract
//!
//! - OXC MUST parse one file into declarations and import specifiers; the
//!   `.tsx` second attempt MUST be explicit in code.
//! - A file with parse errors MUST be refused; no silent reinterpretation.
//! - `SourceType` MUST be the one extension-to-`oxc_span::SourceType` mapping
//!   every Element calls; `Parse` MUST be the one OXC `Parser::new` boundary
//!   and `Parse::Diagnostics` the one diagnostic-to-string projection.
//! - Declares the TypeScript children `Model` (the typed value/source inventory
//!   and the whole-module `Module`/`Section`/`Patch` shape) and `Machine` (the
//!   Read -> Compose -> Validate -> Render -> Diff -> Commit state machine over
//!   OXC plus the `Module`/`Declare` renderers), and `Validate` (the shared
//!   in-process tsrs type-check gate with the structured diagnostic sink,
//!   in-memory overlay and count validator); `Fn` below remains the summary
//!   reader.
//!
//! ## Limits
//!
//! - One parser shared by every Element; no hand scan.
//! - `Fn` returns the summary shape; `Model`/`Machine` are the generation shape
//!   over the same OXC parser.

/// The typed TypeScript source model.
pub mod Model;

/// The TypeScript source state machine over OXC.
pub mod Machine;

/// The tsrs type-check gate for generated TypeScript.
pub mod Validate;

use oxc_allocator::Allocator;
use oxc_ast::ast::{Declaration, Statement};
use oxc_span::SourceType as OxcSourceType;

use crate::{Fault, Summary};

/// The one extension-to-`SourceType` mapping every Element calls.
pub mod SourceType {
	use oxc_span::SourceType as OxcSourceType;

	/// The source type a path's extension names, or `None` for a non-script.
	pub fn Fn(Path:&std::path::Path) -> Option<OxcSourceType> {
		From_Extension(
			Path.extension().and_then(|Each| Each.to_str()).unwrap_or(""),
		)
	}

	/// The source type an extension (without its dot) names, or `None`.
	///
	/// `ts` is unambiguous TypeScript; `mts` is module TypeScript and `cts`
	/// is CommonJS TypeScript (so a `.cts` fragment keeps top-level `return`
	/// semantics); `mjs`/`cjs` keep their explicit module kind, `jsx`/`tsx`
	/// enable JSX, and `js` is unambiguous.
	pub fn From_Extension(Extension:&str) -> Option<OxcSourceType> {
		match Extension {
			"ts" => Some(OxcSourceType::ts()),

			"mts" => Some(OxcSourceType::ts().with_module(true)),

			"cts" => Some(OxcSourceType::ts().with_commonjs(true)),

			"tsx" => Some(OxcSourceType::tsx()),

			"mjs" => Some(OxcSourceType::mjs()),

			"cjs" => Some(OxcSourceType::cjs()),

			"js" => Some(OxcSourceType::unambiguous()),

			"jsx" => Some(OxcSourceType::jsx()),

			_ => None,
		}
	}
}

/// The one OXC parse entry every Element calls.
pub mod Parse {
	use oxc_allocator::Allocator;
	use oxc_parser::{Parser, ParserReturn};
	use oxc_span::SourceType as OxcSourceType;

	/// Parse one source text with the given source type.
	pub fn Fn<'a>(
		Allocator:&'a Allocator,

		Text:&'a str,

		Kind:OxcSourceType,
	) -> ParserReturn<'a> {
		Parser::new(Allocator, Text, Kind).parse()
	}

	/// Parse one source text with the lexed token stream collected.
	///
	/// The blank-line pass reads delimiters, string/template spans and comments
	/// from the token stream and program, so it asks for the same parser with
	/// tokens enabled instead of carrying a hand scanner.
	pub fn Tokens<'a>(
		Allocator:&'a Allocator,

		Text:&'a str,

		Kind:OxcSourceType,
	) -> ParserReturn<'a> {
		Parser::new(Allocator, Text, Kind)
			.with_config(oxc_parser::config::TokensParserConfig)
			.parse()
	}

	/// Parse one source text with the source type its file path names.
	///
	/// An unknown extension keeps the historical Rest/Maintain fallback:
	/// unambiguous JavaScript.
	pub fn File<'a>(
		Allocator:&'a Allocator,

		Text:&'a str,

		FilePath:&str,
	) -> ParserReturn<'a> {
		let Kind = super::SourceType::Fn(std::path::Path::new(FilePath))
			.unwrap_or_else(OxcSourceType::unambiguous);

		Fn(Allocator, Text, Kind)
	}

	/// The diagnostics of one parse, one message per diagnostic.
	pub fn Diagnostics(Return:&ParserReturn<'_>) -> Vec<String> {
		Return.diagnostics.iter().map(|Each| Each.to_string()).collect()
	}
}

/// Parse one TypeScript or JavaScript file.
pub fn Fn(Text:&str) -> Result<Summary::Type, Fault> {
	// `ts()` first: it reads `<T>value` as a type assertion. A file that fails
	// there may be JSX, where `<T>` opens an element - so the second attempt is
	// deliberate and named, not a fallback hidden in a loop.
	let Parsed = {
		let Allocator = Allocator::default();

		let First = Parse::Fn(&Allocator, Text, OxcSourceType::ts());

		if !First.diagnostics.has_errors() {
			Collect(&First.program.body, Text)
		} else {
			let Allocator = Allocator::default();

			let Second = Parse::Fn(&Allocator, Text, OxcSourceType::tsx());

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
