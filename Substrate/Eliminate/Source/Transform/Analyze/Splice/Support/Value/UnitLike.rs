//! # Eliminate::Transform::Analyze::Splice::Support::Value::UnitLike: whether the expression is unit-like

/// Whether the expression's value is unit-like: a block ending in a
/// semicolon, an empty block, an empty tuple, or a `match`/`if` whose
/// branches are unit-like.
pub(in super::super::super) fn Fn(E:&Expr) -> bool {

	match E {
		Expr::Block(Block) => UnitLikeBlock::Fn(&Block.block),

		Expr::Tuple(Tuple) => Tuple.elems.is_empty(),

		Expr::Match(Match) => Match.arms.iter().all(|Arm| Fn(&Arm.body)),

		Expr::If(If) => {
			UnitLikeBlock::Fn(&If.then_branch)

				&& (match &If.else_branch {
					Some((_, Else)) => Fn(Else),

					None => true,
				})
		},

		Expr::Paren(Paren) => Fn(&Paren.expr),

		_ => false,
	}
}

use syn::Expr;

use super::UnitLikeBlock;
