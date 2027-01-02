//! # Eliminate::Stage::TypeScript::Support::Promote::Entry: one TS promotion leaf
//!
//! ## Contract
//!
//! - `Enum`: the former `Promote::Entry` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Eliminate::Stage::TypeScript::Support::Promote` router; propagation behavior is unchanged.

/// One promotion seed in the current module.
pub(in crate::Stage::TypeScript) enum Enum {
	/// A binding whose value is known to be async now (a promoted import).
	Binding(SymbolId),

	/// A function node that must become async (the enclosing function of a
	/// promoted import read, or a promoted local function).
	Function(NodeId),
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
