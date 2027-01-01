//! # Eliminate::Transform::Analyze::Splice::Support::Value::UnitLikeBlock: whether a block yields unit

/// Whether the block yields unit: empty or its last statement is a
/// semicolon-terminated expression or a unit-like expression.
pub(in super::super::super) fn Fn(Block: &syn::Block) -> bool {
	match Block.stmts.last() {
		None => true,

		Some(Stmt::Expr(Node, Semicolon)) => {
			match Semicolon.is_some() {
				true => true,

				false => UnitLike::Fn(Node),
			}
		},

		Some(Stmt::Macro(Mac)) => Mac.semi_token.is_some(),

		_ => false,
	}
}

use syn::Stmt;

use super::UnitLike;
