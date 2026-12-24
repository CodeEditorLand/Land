//! # Eliminate::Stage::TypeScript::Analysis::EnclosingStatement: the statement containing a read

use oxc_semantic::{AstNodes, NodeId};
use oxc_span::{GetSpan, Span};

/// The span of the statement that contains `ID` inside `Container`.
pub(in crate::Stage::TypeScript) fn Fn(
	Nodes:&AstNodes,

	ID:NodeId,

	Container:NodeId,
) -> Option<Span> {
	for Anc in Nodes.ancestors(ID) {
		match Nodes.parent_id(Anc.id()) == Container {
			true => return Some(Anc.span()),

			false => {},
		}
	}

	None
}
