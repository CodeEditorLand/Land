//! # Eliminate::Stage::TypeScript::Binding::NeedsParens: whether the replacement needs wrapping

/// Whether the initialiser must be parenthesised where the read sits: only
/// an operator-like initialiser in an operand position needs the wrap.
pub(in crate::Stage::TypeScript) fn Fn(
	Nodes:&AstNodes,

	RefNodeID:NodeId,

	RefSpan:Span,

	E:&Expression,
) -> bool {

	let Parent = Nodes.parent_kind(RefNodeID);

	let Tight = matches!(
		Parent,

		AstKind::BinaryExpression(_)
			| AstKind::LogicalExpression(_)
			| AstKind::ConditionalExpression(_)
			| AstKind::UnaryExpression(_)
			| AstKind::UpdateExpression(_)
			| AstKind::AwaitExpression(_)
			| AstKind::YieldExpression(_)
			| AstKind::StaticMemberExpression(_)
			| AstKind::ComputedMemberExpression(_)
			| AstKind::PrivateFieldExpression(_)
			| AstKind::TaggedTemplateExpression(_)
			| AstKind::TSAsExpression(_)
			| AstKind::TSSatisfiesExpression(_)
			| AstKind::TSNonNullExpression(_)
			| AstKind::TSTypeAssertion(_)
	);

	let Callee = match Parent {
		AstKind::CallExpression(Call) => Call.callee.span() == RefSpan,

		AstKind::NewExpression(New) => New.callee.span() == RefSpan,

		_ => false,
	};

	match E {
		Expression::ArrowFunctionExpression(_)

		| Expression::FunctionExpression(_)

		| Expression::ClassExpression(_) => {
			Tight || Callee || matches!(Parent, AstKind::ExpressionStatement(_))
		},

		Expression::ObjectExpression(_) => {
			Tight
				|| matches!(
					Parent,

					AstKind::ExpressionStatement(_)
						| AstKind::ArrowFunctionExpression(_)
				)
		},

		Expression::SequenceExpression(_) => true,

		Expression::BinaryExpression(_)

		| Expression::LogicalExpression(_)

		| Expression::ConditionalExpression(_)

		| Expression::AssignmentExpression(_)

		| Expression::AwaitExpression(_)

		| Expression::YieldExpression(_) => Tight || Callee,

		_ => false,
	}
}

use Syntactic::TypeScript::Oxc::{
	Ast::{AstKind, ast::Expression},
	GetSpan,
	Semantic::{AstNodes, NodeId},
	Span,
};
