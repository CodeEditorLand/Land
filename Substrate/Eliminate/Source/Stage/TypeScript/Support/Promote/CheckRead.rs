//! # Eliminate::Stage::TypeScript::Support::Promote::CheckRead: one TS promotion leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Promote::CheckRead` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Eliminate::Stage::TypeScript::Support::Promote` router; propagation behavior is unchanged.

/// Whether a reference is a readable value reference, `Ok(true)` when it is an
/// export name boundary and `Err(reason)` when it cannot be awaited.
pub(super) fn Fn(
	Source: &str,

	Nodes: &AstNodes<'_>,

	IsType: bool,

	IsWrite: bool,

	IsRead: bool,

	RefNodeID: NodeId,

	RefSpan: Span,
) -> Result<bool, String> {
	if IsType {
		return Err(format!(
			"promoted function is referenced in a type position at {}",
			crate::Stage::TypeScript::Support::Import::Identity::At(
				Source,
				RefSpan.start as usize,
			)
		));
	}

	if IsWrite || !IsRead {
		return Err(format!(
			"promoted function is written at {}",
			crate::Stage::TypeScript::Support::Import::Identity::At(
				Source,
				RefSpan.start as usize,
			)
		));
	}

	match crate::Stage::TypeScript::Support::Binding::Exported::Fn(
		Nodes, RefNodeID,
	) {
		true => Ok(true),

		false => Ok(false),
	}
}


use super::Fn::Fn as Fn;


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
