//! # Eliminate::Stage::TypeScript::Binding::Escapes: whether the read sits in a loop or closure

/// Whether the read sits inside a loop or a closure below the declaration's
/// block.
pub(in crate::Stage::TypeScript) fn Fn<'a>(
	Nodes:&AstNodes<'a>,

	Start:NodeId,

	Stop:NodeId,
) -> bool {

	for Node in Nodes.ancestors(Start) {
		match Node.id() == Stop {
			true => return false,

			false => {},
		}

		match Node.kind() {
			AstKind::ArrowFunctionExpression(_)

			| AstKind::Function(_)

			| AstKind::ForStatement(_)

			| AstKind::ForInStatement(_)

			| AstKind::ForOfStatement(_)

			| AstKind::WhileStatement(_)

			| AstKind::DoWhileStatement(_) => return true,

			_ => {},
		}
	}

	true
}

use Syntactic::TypeScript::Oxc::{
	Ast::AstKind,
	Semantic::{AstNodes, NodeId},
};
