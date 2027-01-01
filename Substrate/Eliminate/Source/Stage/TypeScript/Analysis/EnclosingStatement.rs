//! # Eliminate::Stage::TypeScript::Analysis::EnclosingStatement: the statement containing a read

/// The span of the statement that contains `ID` inside `Container`.
pub(in crate::Stage::TypeScript) fn Fn(
	Nodes: &AstNodes,

	ID: NodeId,

	Container: NodeId,
) -> Option<Span> {
	for Anc in Nodes.ancestors(ID) {
		match Nodes.parent_id(Anc.id()) == Container {
			true => return Some(Anc.span()),

			false => {},
		}
	}

	None
}

use Syntactic::TypeScript::Oxc::{
	GetSpan,
	Semantic::{AstNodes, NodeId},
	Span,
};
