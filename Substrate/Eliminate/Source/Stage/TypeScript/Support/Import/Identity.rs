//! # Eliminate::Stage::TypeScript::Support::Import::Identity: the promoted function whose callers follow
//!
//! ## Contract
//!
//! - `Fn(Source:&str, Nodes:&AstNodes, Semantic:&Semantic, NodeID:NodeId) -> Result<Option<SymbolId>, String>`:
//!   `Ok(None)` for an exported default arrow or anonymous default-export
//!   function; `Ok(Some(Symbol))` for a named function declaration, a
//!   variable-bound arrow or function, or an exported named declaration whose
//!   local references are all plain call callees (export names are external
//!   boundaries); `Err(reason)` when the signature change cannot reach its
//!   callers or a type/overload declaration describes the function.
//! - `MUST` refuse an overloaded function declaration (`symbol_declarations`
//!   count other than one), a variable-bound function with an explicit type
//!   annotation, a type-position reference, a write, or a non-call local
//!   reference, and name the concrete shape and source location (mechanism:
//!   `CallsOnly`, `At`).
//!
//! ## Limits
//!
//! - Methods, accessors, generators and anonymous callbacks are refused; their
//!   containing function's reference stays static.
//! - A type declaration that duplicates a promoted signature without naming the
//!   function is not detectable here; the caller-shape guards refuse only
//!   references that resolve to the promoted symbol.

/// The propagated symbol of a promoted function, or `None` when it has no
/// local callers to update; an `Err` names the concrete blocker.
pub(in crate::Stage::TypeScript) fn Fn(
	Source: &str,

	Nodes: &AstNodes<'_>,

	Semantic: &Semantic<'_>,

	NodeID: NodeId,
) -> Result<Option<SymbolId>, String> {
	let Scoping = Semantic.scoping();

	match Nodes.kind(NodeID) {
		AstKind::ArrowFunctionExpression(Arrow) => {
			match Nodes.parent_kind(NodeID) {
				AstKind::ExportDefaultDeclaration(_) => Ok(None),

				AstKind::VariableDeclarator(Decl) => {
					match Decl.type_annotation.is_none() {
						true => {},

						false => {
							return Err(format!(
								"promoted arrow has an explicit variable type annotation at {}",
								At(Source, Arrow.span.start as usize)
							));
						},
					}

					match Decl.init.as_ref().map(|Each| Each.span())
						== Some(Arrow.span)
					{
						true => {},

						false => {
							return Err(format!(
								"promoted arrow at {} is not the direct variable initialiser",
								At(Source, Arrow.span.start as usize)
							));
						},
					}

					let BindingPattern::BindingIdentifier(Id) = &Decl.id else {
						return Err(format!(
							"promoted arrow at {} is bound by a pattern",
							At(Source, Arrow.span.start as usize)
						));
					};

					let Symbol = Id.symbol_id.get().ok_or_else(|| {
						format!(
							"promoted arrow at {} has no resolved binding",
							At(Source, Arrow.span.start as usize)
						)
					})?;

					CallsOnly(Source, Nodes, Semantic, Symbol)?;

					Ok(Some(Symbol))
				},

				_ => {
					Err(format!(
						"promoted arrow at {} is not exported or bound to a variable whose callers can be updated",
						At(Source, Arrow.span.start as usize)
					))
				},
			}
		},

		AstKind::Function(Func) => {
			match Func.r#type {
				FunctionType::FunctionDeclaration => {
					let Some(Id) = &Func.id else {
						return match Nodes.parent_kind(NodeID) {
							AstKind::ExportDefaultDeclaration(_) => Ok(None),

							_ => {
								Err(format!(
									"promoted anonymous function at {} is not exported",
									At(Source, Func.span.start as usize)
								))
							},
						};
					};

					let Symbol = Id.symbol_id.get().ok_or_else(|| {
						format!(
							"promoted function at {} has no resolved binding",
							At(Source, Func.span.start as usize)
						)
					})?;

					match Scoping.symbol_declarations(Symbol).count() == 1 {
						true => {},

						false => {
							return Err(format!(
								"promoted function declaration has overload declarations at {}",
								At(Source, Func.span.start as usize)
							));
						},
					}

					CallsOnly(Source, Nodes, Semantic, Symbol)?;

					Ok(Some(Symbol))
				},

				FunctionType::FunctionExpression => {
					match Nodes.parent_kind(NodeID) {
						AstKind::VariableDeclarator(Decl) => {
							match Decl.type_annotation.is_none() {
								true => {},

								false => {
									return Err(format!(
										"promoted function expression has an explicit variable type annotation at {}",
										At(Source, Func.span.start as usize)
									));
								},
							}

							match Decl.init.as_ref().map(|Each| Each.span())
								== Some(Func.span)
							{
								true => {},

								false => {
									return Err(format!(
										"promoted function expression at {} is not the direct variable initialiser",
										At(Source, Func.span.start as usize)
									));
								},
							}

							let BindingPattern::BindingIdentifier(Id) = &Decl.id
							else {
								return Err(format!(
									"promoted function expression at {} is bound by a pattern",
									At(Source, Func.span.start as usize)
								));
							};

							let Symbol = Id.symbol_id.get().ok_or_else(|| {
								format!(
									"promoted function expression at {} has no resolved binding",
									At(Source, Func.span.start as usize)
								)
							})?;

							CallsOnly(Source, Nodes, Semantic, Symbol)?;

							Ok(Some(Symbol))
						},

						_ => {
							Err(format!(
								"promoted function expression at {} is not exported or bound to a variable whose callers can be updated",
								At(Source, Func.span.start as usize)
							))
						},
					}
				},

				_ => {
					Err(format!(
						"promoted function at {} has no body to rewrite",
						At(Source, Func.span.start as usize)
					))
				},
			}
		},

		_ => {
			Err(format!(
				"promoted target at {} is not a function",
				At(Source, Nodes.kind(NodeID).span().start as usize)
			))
		},
	}
}

/// Whether every local reference to the symbol is a plain call callee.
fn CallsOnly(
	Source: &str,

	Nodes: &AstNodes<'_>,

	Semantic: &Semantic<'_>,

	Symbol: SymbolId,
) -> Result<(), String> {
	let Scoping = Semantic.scoping();

	for ReferenceID in Scoping.get_resolved_reference_ids(Symbol) {
		let Reference = Scoping.get_reference(*ReferenceID);

		let RefSpan = Semantic.reference_span(Reference);

		if Reference.is_type() || Reference.flags().is_value_as_type() {
			return Err(format!(
				"promoted function is referenced in a type position at {}",
				At(Source, RefSpan.start as usize)
			));
		}

		if Reference.is_write() || !Reference.is_read() {
			return Err(format!(
				"promoted function is written at {}",
				At(Source, RefSpan.start as usize)
			));
		}

		let RefNodeID = Reference.node_id();

		match crate::Stage::TypeScript::Support::Binding::Exported::Fn(
			Nodes, RefNodeID,
		) {
			false => {},

			true => continue,
		}

		match crate::Stage::TypeScript::Support::Import::Await::Caller(
			Nodes, RefNodeID, RefSpan,
		) {
			Some(_) => {},

			None => {
				return Err(format!(
					"promoted function has a non-call reference at {}",
					At(Source, RefSpan.start as usize)
				));
			},
		}
	}

	Ok(())
}

/// A source location label for a blocker.
pub(in crate::Stage::TypeScript) fn At(Source: &str, Offset: usize) -> String {
	let Offset = Offset.min(Source.len());

	let mut Line = 1usize;

	let mut Column = 1usize;

	for (Index, Character) in Source.char_indices() {
		if Index >= Offset {
			break;
		}

		match Character {
			'\n' => {
				Line += 1;

				Column = 1;
			},

			_ => Column += 1,
		}
	}

	format!("line {Line}:{Column}")
}

use Syntactic::TypeScript::Oxc::{
	Ast::{
		AstKind,
		ast::{BindingPattern, FunctionType},
	},
	GetSpan,
	Semantic::{AstNodes, NodeId, Semantic, SymbolId},
};