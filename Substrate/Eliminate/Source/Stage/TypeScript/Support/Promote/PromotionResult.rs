//! # Eliminate::Stage::TypeScript::Support::Promote::PromotionResult: one TS promotion leaf
//!
//! ## Contract
//!
//! - `Struct`: the former `Promote::PromotionResult` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Eliminate::Stage::TypeScript::Support::Promote` router; propagation behavior is unchanged.

/// The edits and promoted export names of one module promotion, or a blocker.
pub(in crate::Stage::TypeScript) struct Struct {
	/// The byte edits to apply.
	pub Edits: Vec<(usize, usize, String)>,

	/// Exported names of the functions promoted in this module.
	pub Exports: Vec<String>,

	/// The first concrete blocker, when the promotion cannot soundly apply.
	pub Blocker: Option<String>,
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
