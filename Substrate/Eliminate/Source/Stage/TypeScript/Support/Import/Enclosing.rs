//! # Eliminate::Stage::TypeScript::Support::Import::Enclosing: the function body a read awaits in
//!
//! ## Contract
//!
//! - `Fn(Nodes:&AstNodes, RefNodeID:NodeId, RefSpan:Span) -> Option<EnclosingFunction>`:
//!   the nearest arrow or function node whose body contains the read; `None`
//!   when the read is at top level, outside a body (parameter list, type
//!   annotation, decorator or computed key) or behind a class field, static
//!   block or class barrier, or when the function is a method, accessor or
//!   object method whose keyword position this pass does not rewrite.
//!
//! ## Limits
//!
//! - A nested function inside a barrier is found before the barrier, so its won
//!   body remains awaitable.

/// The enclosing function node and its body span.
pub(in crate::Stage::TypeScript) struct EnclosingFunction {
	/// Node id of the arrow or function node.
	pub NodeID: NodeId,

	/// Full span of the arrow or function node.
	pub Span: Span,
}

/// The nearest awaitable enclosing function of a read, or `None`.
pub(in crate::Stage::TypeScript) fn Fn(
	Nodes: &AstNodes<'_>,

	RefNodeID: NodeId,

	RefSpan: Span,
) -> Option<EnclosingFunction> {
	for Node in Nodes.ancestors(RefNodeID) {
		match Node.kind() {
			AstKind::ArrowFunctionExpression(Arrow) => {
				let Body = Arrow.body.span();

				match RefSpan.start >= Body.start
					&& RefSpan.end <= Body.end
				{
					true => {
						return Some(EnclosingFunction {
							NodeID: Node.id(),

							Span: Arrow.span,
						});
					},

					false => return None,
				}
			},

			AstKind::Function(Func) => {
				let Some(Body) = &Func.body else {
					return None;
				};

				match RefSpan.start >= Body.span.start
					&& RefSpan.end <= Body.span.end
				{
					true => {},

					false => return None,
				}

				match Nodes.parent_kind(Node.id()) {
					AstKind::MethodDefinition(_)
					| AstKind::ObjectMethodProperty(_)
					| AstKind::PropertyDefinition(_) => return None,

					_ => {},
				}

				return Some(EnclosingFunction {
					NodeID: Node.id(),

					Span: Func.span,
				});
			},

			AstKind::PropertyDefinition(_)
			| AstKind::StaticBlock(_)
			| AstKind::Class(_)
			| AstKind::MethodDefinition(_)
			| AstKind::ObjectMethodProperty(_) => return None,

			_ => {},
		}
	}

	None
}

use Syntactic::TypeScript::Oxc::{
	Ast::AstKind,
	GetSpan,
	Semantic::{AstNodes, NodeId},
	Span,
};
