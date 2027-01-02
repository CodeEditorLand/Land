//! # Eliminate::Stage::TypeScript::Support::Import::Lazy: convert default imports used by awaitable functions
//!
//! ## Contract
//!
//! - `Fn(Source:&str, FilePath:&str, Options:&Options) -> Result::ContractResultType<Option<String>>`:
//!   parse `Source` through the shared OXC boundary and convert the first
//!   default value import whose reads all sit in awaitable function bodies into
//!   `(await import("<specifier>")).default` at each read, removing the import
//!   declaration; every promoted function becomes `async` and a synchronous
//!   return annotation is wrapped as `Promise<...>`; local callers of each
//!   promoted named function gain `await` recursively while their containing
//!   functions are promoted too.
//! - `MUST` keep the import when any read is a write, type, export name,
//!   shorthand property, top-level use or non-awaitable position, when the
//!   enclosing function is not promotable, when a local caller shape cannot
//!   become async or a promoted function's callers cannot all be updated, when
//!   the declaration carries a comment unless `Options.Body.InlineComments` is
//!   set, or when the rewritten text does not parse (mechanism:
//!   `Enclosing::Fn`, `Identity::Fn`, `Entry::Parses::Fn`). A local reference
//!   that is an export name is an external boundary: its containing file's
//!   callers are updated separately.
//! - `MUST` parenthesise an awaited call where its parent binds tighter than
//!   `await` (mechanism: `Await::NeedsParens`).
//! - Refuses a parse diagnostic as `Error::ContractErrorEnum::Script`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Converts one import per pass; the caller re-parses before the next.
//! - Cross-file callers of an exported promoted function are outside this file;
//!   the caller files must be updated with the new `Promise<...>` signature.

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
		match TryImport(Source, FilePath, Options, &Semantic, Import) {
			Some(Next) => return Ok(Some(Next)),

			None => {},
		}
	}

	Ok(None)
}

/// One function the pass promotes to `async`.
struct PendingFunction {
	NodeID: NodeId,

	Span: Span,

	AlreadyAsync: bool,

	ReturnWrap: Option<(usize, usize, String)>,
}

/// Try converting one default import; `None` keeps it untouched.
fn TryImport(
	Source: &str,

	FilePath: &str,

	Options: &Options::ContractOptionsRow,

	Semantic: &Semantic<'_>,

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

	let mut Pending: Vec<PendingFunction> = Vec::new();

	let mut CallSites: Vec<(usize, usize)> = Vec::new();

	let mut FirstUse: Option<usize> = None;

	for ReferenceID in References {
		let Reference = Scoping.get_reference(*ReferenceID);

		match Reference.is_read()
			&& !Reference.is_write()
			&& !Reference.is_type()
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

		let Target = super::Enclosing::Fn(Nodes, RefNodeID, RefSpan)?;

		PushFunction(&mut Pending, Nodes, Source, Target.NodeID, Target.Span)?;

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

	let mut Index = 0usize;

	while Index < Pending.len() {
		let Each = Pending[Index].NodeID;

		let AlreadyAsync = Pending[Index].AlreadyAsync;

		Index += 1;

		match AlreadyAsync {
			true => continue,

			false => {},
		}

		let Symbol = match super::Identity::Fn(Nodes, Semantic, Each) {
			Some(Some(Symbol)) => Symbol,

			Some(None) => continue,

			None => return None,
		};

		for ReferenceID in Scoping.get_resolved_reference_ids(Symbol) {
			let Reference = Scoping.get_reference(*ReferenceID);

			match Reference.is_read()
				&& !Reference.is_write()
				&& !Reference.is_type()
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

				true => continue,
			}

			let (CallID, CallSpan) =
				super::Await::Caller(Nodes, RefNodeID, RefSpan)?;

			let Start = CallSpan.start as usize;

			let End = CallSpan.end as usize;

			match CallSites.iter().any(|(EachStart, EachEnd)| {
				*EachStart == Start && *EachEnd == End
			}) {
				true => continue,

				false => {},
			}

			let CallText = Source.get(Start..End)?;

			let Replacement = match super::Await::NeedsParens(
				Nodes, CallID, CallSpan,
			) {
				true => format!("(await {CallText})"),

				false => format!("await {CallText}"),
			};

			CallSites.push((Start, End));

			Edits.push((Start, End, Replacement));

			let Caller = super::Enclosing::Fn(Nodes, RefNodeID, RefSpan)?;

			PushFunction(
				&mut Pending,
				Nodes,
				Source,
				Caller.NodeID,
				Caller.Span,
			)?;
		}
	}

	for Each in &Pending {
		match Each.AlreadyAsync {
			true => continue,

			false => {},
		}

		Edits.push((
			Each.Span.start as usize,
			Each.Span.start as usize,
			"async ".to_string(),
		));

		if let Some((Start, End, Text)) = &Each.ReturnWrap {
			Edits.push((*Start, *End, Text.clone()));
		}
	}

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

/// Record one function to promote, computing its return wrap once.
fn PushFunction(
	Pending: &mut Vec<PendingFunction>,

	Nodes: &AstNodes<'_>,

	Source: &str,

	NodeID: NodeId,

	Span: Span,
) -> Option<()> {
	match Pending.iter().any(|Item| Item.NodeID == NodeID) {
		true => return Some(()),

		false => {},
	}

	let (AlreadyAsync, ReturnType) = match Nodes.kind(NodeID) {
		AstKind::ArrowFunctionExpression(Arrow) => {
			(Arrow.r#async, Arrow.return_type.as_deref())
		},

		AstKind::Function(Func) => {
			(Func.r#async, Func.return_type.as_deref())
		},

		_ => return None,
	};

	let ReturnWrap = match AlreadyAsync {
		true => None,

		false => super::Async::ReturnWrap(Source, ReturnType),
	};

	Pending.push(PendingFunction { NodeID, Span, AlreadyAsync, ReturnWrap });

	Some(())
}

use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::{AstKind, ast::*},
	GetSpan,
	Semantic::{AstNodes, NodeId, Semantic, SemanticBuilder},
	Span,
};

use crate::Contract::Options;