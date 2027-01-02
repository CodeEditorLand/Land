//! # Eliminate::Stage::TypeScript::Support::Promote::Fn: one TS promotion leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Promote::Fn` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Eliminate::Stage::TypeScript::Support::Promote` router; propagation behavior is unchanged.

/// Promote the functions and await the callers named by `Entries`.
pub(in crate::Stage::TypeScript) fn Fn(
	Source: &str,

	Program: &Program<'_>,

	Nodes: &AstNodes<'_>,

	Semantic: &Semantic<'_>,

	Entries: &[Entry],
) -> PromotionResult {
	let Scoping = Semantic.scoping();

	let Exported = ExportedNames(Program, Scoping);

	let mut Edits: Vec<(usize, usize, String)> = Vec::new();

	let mut Pending: Vec<PendingFunction> = Vec::new();

	let mut Exports: Vec<String> = Vec::new();

	let mut Blocker: Option<String> = None;

	for Each in Entries {
		if Blocker.is_some() {
			break;
		}

		match Each {
			Entry::Function(NodeID) => {
				match EnsurePending(&mut Pending, Nodes, Source, *NodeID) {
					Ok(_) => {},

					Err(Why) => Blocker = Some(Why),
				}
			},

			Entry::Binding(Symbol) => {
				for ReferenceID in Scoping.get_resolved_reference_ids(*Symbol) {
					if Blocker.is_some() {
						break;
					}

					let Reference = Scoping.get_reference(*ReferenceID);

					let RefSpan = Semantic.reference_span(Reference);

					match CheckRead(
						Source,
						Nodes,
						Reference.is_type() || Reference.flags().is_value_as_type(),
						Reference.is_write(),
						Reference.is_read(),
						Reference.node_id(),
						RefSpan,
					) {
						Ok(ExportBoundary) => {
							match ExportBoundary {
								true => continue,

								false => {},
							}
						},

						Err(Why) => {
							Blocker = Some(Why);

							break;
						},
					}

					let Some((CallID, CallSpan)) =
						crate::Stage::TypeScript::Support::Import::Await::Caller(
							Nodes,
							Reference.node_id(),
							RefSpan,
						)
					else {
						Blocker = Some(format!(
							"promoted import is used as a value, not a direct call, at {}",
							crate::Stage::TypeScript::Support::Import::Identity::At(
								Source,
								RefSpan.start as usize,
							)
						));

						break;
					};

					match AwaitEdit(Source, Nodes, CallID, CallSpan) {
						Some(Edit) => Edits.push(Edit),

						None => {
							Blocker = Some(format!(
								"promoted import call at {} cannot be read for rewriting",
								crate::Stage::TypeScript::Support::Import::Identity::At(
									Source,
									CallSpan.start as usize,
								)
							));

							break;
						},
					}

					let Some(Target) = crate::Stage::TypeScript::Support::Import::Enclosing::Fn(
						Nodes,
						Reference.node_id(),
						RefSpan,
					) else {
						Blocker = Some(format!(
							"promoted call at {} is outside a promotable function body (top level, method, accessor, constructor or class field)",
							crate::Stage::TypeScript::Support::Import::Identity::At(
								Source,
								RefSpan.start as usize,
							)
						));

						break;
					};

					if let Err(Why) =
						EnsurePending(&mut Pending, Nodes, Source, Target.NodeID)
					{
						Blocker = Some(Why);

						break;
					}
				}
			},
		}
	}

	let mut Index = 0usize;

	while Blocker.is_none() && Index < Pending.len() {
		let Each = Pending[Index].NodeID;

		let EachSpan = Pending[Index].Span;

		let EachWrap = Pending[Index].ReturnWrap.clone();

		Index += 1;

		let SymbolOption = match crate::Stage::TypeScript::Support::Import::Identity::Fn(
			Source, Nodes, Semantic, Each,
		) {
			Ok(Value) => Value,

			Err(Why) => {
				Blocker = Some(Why);

				break;
			},
		};

		Edits.push((
			EachSpan.start as usize,
			EachSpan.start as usize,
			"async ".to_string(),
		));

		if let Some((Start, End, Text)) = EachWrap {
			Edits.push((Start, End, Text));
		}

		match SymbolOption {
			None => {
				match matches!(
					Nodes.parent_kind(Each),
					AstKind::ExportDefaultDeclaration(_)
				) {
					true => PushExport(&mut Exports, "default"),

					false => {},
				}
			},

			Some(Symbol) => {
				for (SymbolID, Name) in &Exported {
					match *SymbolID == Symbol {
						true => PushExport(&mut Exports, Name),

						false => {},
					}
				}

				for ReferenceID in Scoping.get_resolved_reference_ids(Symbol) {
					if Blocker.is_some() {
						break;
					}

					let Reference = Scoping.get_reference(*ReferenceID);

					let RefSpan = Semantic.reference_span(Reference);

					match CheckRead(
						Source,
						Nodes,
						Reference.is_type() || Reference.flags().is_value_as_type(),
						Reference.is_write(),
						Reference.is_read(),
						Reference.node_id(),
						RefSpan,
					) {
						Ok(ExportBoundary) => {
							match ExportBoundary {
								true => continue,

								false => {},
							}
						},

						Err(Why) => {
							Blocker = Some(Why);

							break;
						},
					}

					let Some((CallID, CallSpan)) =
						crate::Stage::TypeScript::Support::Import::Await::Caller(
							Nodes,
							Reference.node_id(),
							RefSpan,
						)
					else {
						Blocker = Some(format!(
							"promoted function has a non-call reference at {}",
							crate::Stage::TypeScript::Support::Import::Identity::At(
								Source,
								RefSpan.start as usize,
							)
						));

						break;
					};

					match AwaitEdit(Source, Nodes, CallID, CallSpan) {
						Some(Edit) => Edits.push(Edit),

						None => {
							Blocker = Some(format!(
								"promoted call at {} cannot be read for rewriting",
								crate::Stage::TypeScript::Support::Import::Identity::At(
									Source,
									CallSpan.start as usize,
								)
							));

							break;
						},
					}

					let Some(Caller) = crate::Stage::TypeScript::Support::Import::Enclosing::Fn(
						Nodes,
						Reference.node_id(),
						RefSpan,
					) else {
						Blocker = Some(format!(
							"promoted function call at {} is outside a promotable function body (top level, method, accessor, constructor or class field)",
							crate::Stage::TypeScript::Support::Import::Identity::At(
								Source,
								RefSpan.start as usize,
							)
						));

						break;
					};

					if let Err(Why) =
						EnsurePending(&mut Pending, Nodes, Source, Caller.NodeID)
					{
						Blocker = Some(Why);

						break;
					}
				}
			},
		}
	}

	PromotionResult { Edits, Exports, Blocker }
}


use super::PromotionResult::Struct as PromotionResult;
use super::Entry::Enum as Entry;
use super::PendingFunction::Struct as PendingFunction;
use super::CheckRead::Fn as CheckRead;
use super::AwaitEdit::Fn as AwaitEdit;
use super::EnsurePending::Fn as EnsurePending;
use super::PushExport::Fn as PushExport;
use super::ExportedNames::Fn as ExportedNames;


use Syntactic::TypeScript::Oxc::{
	Ast::{
		AstKind,
		ast::{
			BindingPattern, Declaration, ExportDefaultDeclarationKind,
			Expression, ModuleExportName, Program, Statement,
		},
	},
	GetSpan,
	Semantic::{AstNodes, NodeId, Semantic, SymbolId},
	Span,
};
