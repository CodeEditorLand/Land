//! # Eliminate::Transform::Apply::Rewrite::IsTargetIdentifier: a bare path to the target

/// Whether the expression is a bare path naming the target.
pub(super) fn Fn(E: &Expr, Target: &str) -> bool {
	match E {
		Expr::Path(Path) => {
			match Path.qself.is_none() {
				true => {
					match Path.path.get_ident() {
						Some(Identifier) => Identifier == Target,

						None => false,
					}
				},

				false => false,
			}
		},

		_ => false,
	}
}

use syn::Expr;
