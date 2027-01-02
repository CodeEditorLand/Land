//! # Eliminate::Stage::TypeScript::Support::Import::Lazy: convert default imports used by awaitable functions
//!
//! ## Contract
//!
//! - `Fn(Source:&str, FilePath:&str, Options:&Options, Denied:&[String]) -> Result::ContractResultType<Option<String>>`:
//!   parse `Source` through the shared OXC boundary and convert the first
//!   default value import whose reads all sit in awaitable function bodies into
//!   `(await import("<specifier>")).default` at each read, removing the import
//!   declaration; every promoted function becomes `async`, a synchronous
//!   return annotation is wrapped as `Promise<...>`, and local callers of each
//!   promoted function gain `await` recursively through `Support::Promote`.
//! - `MUST` refuse the conversion when `Support::Promote` reports a blocker or
//!   when one of its promoted export names is listed in `Denied` (a workspace
//!   blocker refused this export).
//! - `MUST` keep the import when any read is a write, type, export name,
//!   shorthand property, top-level use or non-awaitable position, when the
//!   declaration carries a comment unless `Options.Body.InlineComments` is set,
//!   or when the rewritten text does not parse (mechanism: `Enclosing::Fn`,
//!   `Promote::Fn::Fn`, `Entry::Parses::Fn`).
//! - Refuses a parse diagnostic as `Error::ContractErrorEnum::Script`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Converts one import per pass; the caller re-parses before the next.
//! - Cross-file callers of an exported promoted function are propagated by
//!   `Stage::TypeScript::Propagate`; a refused export arrives here as `Denied`.

/// Convert the first eligible default import, or report none.
///
/// # Errors
///
/// Returns `Error::ContractErrorEnum::Script` when the source does not parse
/// under the file's language.
pub(in crate::Stage::TypeScript) fn Fn(
	Source: &str,

	FilePath: &str,

	Options: &Options::ContractOptionsRow,

	Denied: &[String],
) -> crate::Contract::Result::ContractResultType<Option<String>> {
	let Language =
		crate::Stage::TypeScript::Support::Entry::LanguageOf::Fn(FilePath)?;

	let Allocator = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn::Fn(&Allocator, Source, Language);

	match Parsed.diagnostics.is_empty() {
		true => {},

		false => {
			return Err(crate::Contract::Error::ContractErrorEnum::Script {
				Path: FilePath.to_string(),

				Source: Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed)
					.join("; "),
			});
		},
	}

	let Program = Parsed.program;

	let Built = SemanticBuilder::new().with_build_nodes(true).build(&Program);

	let Semantic = Built.semantic;

	let Imports = super::Declaration::Fn(&Program);

	for Import in &Imports {
		match TryImport(
			Source,
			FilePath,
			Options,
			Denied,
			&Semantic,
			&Program,
			Import,
		) {
			Some(Next) => return Ok(Some(Next)),

			None => {},
		}
	}

	Ok(None)
}

/// Try converting one default import; `None` keeps it untouched.
fn TryImport(
	Source: &str,

	FilePath: &str,

	Options: &Options::ContractOptionsRow,

	Denied: &[String],

	Semantic: &Semantic<'_>,

	Program: &Program<'_>,

	Import: &super::Declaration::DefaultImport,
) -> Option<String> {
	let Scoping = Semantic.scoping();

	let Nodes = Semantic.nodes();

	let ImportSymbol = Scoping
		.symbol_ids()
		.find(|Each| Scoping.symbol_span(*Each) == Import.Specifier)?;

	let References = Scoping.get_resolved_reference_ids(ImportSymbol);

	match References.is_empty() {
		true => return None,

		false => {},
	}

	let SourceText =
		Source.get(Import.Source.start as usize..Import.Source.end as usize)?;

	let Replacement = format!("(await import({SourceText})).default");

	let mut Edits: Vec<(usize, usize, String)> = Vec::new();

	let mut Seeds: Vec<crate::Stage::TypeScript::Support::Promote::Entry::Enum> =
		Vec::new();

	let mut FirstUse: Option<usize> = None;

	for ReferenceID in References {
		let Reference = Scoping.get_reference(*ReferenceID);

		match Reference.is_read()
			&& !Reference.is_write()
			&& !Reference.is_type()
			&& !Reference.flags().is_value_as_type()
		{
			true => {},

			false => return None,
		}

		let RefSpan = Semantic.reference_span(Reference);

		let RefNodeID = Reference.node_id();

		match crate::Stage::TypeScript::Support::Binding::Exported::Fn(
			Nodes, RefNodeID,
		) {
			false => {},

			true => return None,
		}

		match Nodes.parent_kind(RefNodeID) {
			AstKind::ObjectProperty(Property) => {
				match Property.shorthand && Property.value.span() == RefSpan {
					true => return None,

					false => {},
				}
			},

			_ => {},
		}

		let Target = crate::Stage::TypeScript::Support::Import::Enclosing::Fn(
			Nodes, RefNodeID, RefSpan,
		)?;

		Seeds.push(crate::Stage::TypeScript::Support::Promote::Entry::Enum::Function(
			Target.NodeID,
		));

		FirstUse = Some(match FirstUse {
			Some(Current) => Current.min(RefSpan.start as usize),

			None => RefSpan.start as usize,
		});

		Edits.push((
			RefSpan.start as usize,
			RefSpan.end as usize,
			Replacement.clone(),
		));
	}

	let Promotion = crate::Stage::TypeScript::Support::Promote::Fn::Fn(
		Source, Program, Nodes, Semantic, &Seeds,
	);

	match Promotion.Blocker {
		Some(_) => return None,

		None => {},
	}

	match Promotion
		.Exports
		.iter()
		.any(|Name| Denied.iter().any(|Deny| Deny == Name))
	{
		true => return None,

		false => {},
	}

	Edits.extend(Promotion.Edits);

	let Leading =
		crate::Stage::TypeScript::Support::Edit::Leading::Fn(
			Source,
			Import.Declaration.start as usize,
		);

	let DeclarationText = Source
		.get(Import.Declaration.start as usize..Import.Declaration.end as usize)?;

	match DeclarationText.contains("//") || DeclarationText.contains("/*") {
		true => return None,

		false => {},
	}

	match Leading {
		Some((BlockStart, BlockEnd)) => {
			match Options.Body.InlineComments {
				false => return None,

				true => {
					let CommentText = Source
						.get(BlockStart..BlockEnd)
						.unwrap_or("")
						.to_string();

					let UseLine = match FirstUse {
						Some(Offset) => Source
							.get(..Offset)
							.and_then(|Head| Head.rfind('\n'))
							.map(|Index| Index + 1)
							.unwrap_or(0),

						None => return None,
					};

					Edits.push((BlockStart, BlockEnd, String::new()));

					Edits.push((UseLine, UseLine, CommentText));
				},
			}
		},

		None => {},
	}

	let (Start, End) =
		crate::Stage::TypeScript::Support::Edit::LineRange::Fn(
			Source,
			Import.Declaration,
		);

	Edits.push((Start, End, String::new()));

	let Next =
		crate::Stage::TypeScript::Support::Edit::Apply::Fn(Source, Edits)
			.ok()?;

	match crate::Stage::TypeScript::Support::Entry::Parses::Fn(&Next, FilePath)
	{
		true => Some(Next),

		false => None,
	}
}

use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::{AstKind, ast::*},
	GetSpan,
	Semantic::{Semantic, SemanticBuilder},
};

use crate::Contract::Options;
