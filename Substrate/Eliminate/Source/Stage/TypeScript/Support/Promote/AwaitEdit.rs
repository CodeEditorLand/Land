//! # Eliminate::Stage::TypeScript::Support::Promote::AwaitEdit: one TS promotion leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Promote::AwaitEdit` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Eliminate::Stage::TypeScript::Support::Promote` router; propagation behavior is unchanged.

/// The `await` edit replacing one call expression.
pub(super) fn Fn(
	Source: &str,

	Nodes: &AstNodes<'_>,

	CallID: NodeId,

	CallSpan: Span,
) -> Option<(usize, usize, String)> {
	let Start = CallSpan.start as usize;

	let End = CallSpan.end as usize;

	let Text = Source.get(Start..End)?;

	let Replacement = match crate::Stage::TypeScript::Support::Import::Await::NeedsParens(
		Nodes, CallID, CallSpan,
	) {
		true => format!("(await {Text})"),

		false => format!("await {Text}"),
	};

	Some((Start, End, Replacement))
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
