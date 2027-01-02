//! # Eliminate::Stage::TypeScript::Support::Import::Identity: the promoted function whose callers follow
//!
//! ## Contract
//!
//! - `Fn(Nodes:&AstNodes, Semantic:&Semantic, NodeID:NodeId) -> Option<Option<SymbolId>>`:
//!   `Some(None)` for an exported default arrow or anonymous default-export
//!   function (signature change is the requested export change); `Some(Some(Symbol))`
//!   for a named function declaration, a variable-bound arrow or function, or an
//!   exported named declaration, accepted only when every local reference to
//!   the symbol is a plain call callee (export names are external boundaries,
//!   mechanism: `Await::CallsOnly`); `None` when the signature change cannot
//!   reach its callers.
//! - `MUST` refuse an overloaded function declaration (`symbol_declarations`
//!   count other than one) and a variable-bound function whose declarator has
//!   an explicit type annotation, so overload signatures and declared function
//!   types stay consistent (mechanism: `Scoping::symbol_declarations`,
//!   `Decl.type_annotation`).
//!
//! ## Limits
//!
//! - Methods, accessors, generators and anonymous callbacks are refused; their
//!   containing function's reference stays static.

/// The propagated symbol of a promoted function, or `None` when it has no
/// local callers to update.
pub(in crate::Stage::TypeScript) fn Fn(
	Nodes: &AstNodes<'_>,

	Semantic: &Semantic<'_>,

	NodeID: NodeId,
) -> Option<Option<SymbolId>> {
	let Scoping = Semantic.scoping();

	match Nodes.kind(NodeID) {
		AstKind::ArrowFunctionExpression(Arrow) => {
			match Nodes.parent_kind(NodeID) {
				AstKind::ExportDefaultDeclaration(_) => Some(None),

				AstKind::VariableDeclarator(Decl) => {
					match Decl.type_annotation.is_none() {
						true => {},

						false => return None,
					}

					match Decl.init.as_ref().map(|Each| Each.span())
						== Some(Arrow.span)
					{
						true => {},

						false => return None,
					}

					let BindingPattern::BindingIdentifier(Id) = &Decl.id else {
						return None;
					};

					let Symbol = Id.symbol_id.get()?;

					match super::Await::CallsOnly(Nodes, Semantic, Symbol) {
						true => Some(Some(Symbol)),

						false => None,
					}
				},

				_ => None,
			}
		},

		AstKind::Function(Func) => {
			match Func.r#type {
				FunctionType::FunctionDeclaration => {
					let Some(Id) = &Func.id else {
						return match Nodes.parent_kind(NodeID) {
							AstKind::ExportDefaultDeclaration(_) => Some(None),

							_ => None,
						};
					};

					let Symbol = Id.symbol_id.get()?;

					match Scoping.symbol_declarations(Symbol).count() == 1 {
						true => {},

						false => return None,
					}

					match super::Await::CallsOnly(Nodes, Semantic, Symbol) {
						true => Some(Some(Symbol)),

						false => None,
					}
				},

				FunctionType::FunctionExpression => {
					match Nodes.parent_kind(NodeID) {
						AstKind::VariableDeclarator(Decl) => {
							match Decl.type_annotation.is_none() {
								true => {},

								false => return None,
							}

							match Decl.init.as_ref().map(|Each| Each.span())
								== Some(Func.span)
							{
								true => {},

								false => return None,
							}

							let BindingPattern::BindingIdentifier(Id) = &Decl.id
							else {
								return None;
							};

							let Symbol = Id.symbol_id.get()?;

							match super::Await::CallsOnly(
								Nodes, Semantic, Symbol,
							) {
								true => Some(Some(Symbol)),

								false => None,
							}
						},

						_ => None,
					}
				},

				_ => None,
			}
		},

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::{
	Ast::{
		AstKind,
		ast::{BindingPattern, FunctionType},
	},
	GetSpan,
	Semantic::{AstNodes, NodeId, Semantic, SymbolId},
};