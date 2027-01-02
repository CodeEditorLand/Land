//! # Eliminate::Stage::TypeScript::Support::Promote::PendingFunction: one TS promotion leaf
//!
//! ## Contract
//!
//! - `Struct`: the former `Promote::PendingFunction` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Eliminate::Stage::TypeScript::Support::Promote` router; propagation behavior is unchanged.

/// One function to promote to async.
pub(super) struct Struct {
	pub(super) NodeID: NodeId,

	pub(super) Span: Span,

	pub(super) ReturnWrap: Option<(usize, usize, String)>,
}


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
