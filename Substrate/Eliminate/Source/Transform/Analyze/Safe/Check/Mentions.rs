//! # Eliminate::Transform::Analyze::Safe::Check::Mentions: whether the expression mentions one of the names

/// Whether the expression mentions one of the names.
pub(in crate::Transform::Analyze::Safe) fn Fn(
	E: &Expr,

	Names: &[String],
) -> bool {
	struct Walker<'a> {
		/// The names to look for.
		Names: &'a [String],

		/// True once one is seen.
		Found: bool,
	}

	impl<'ast> Visit<'ast> for Walker<'_> {
		fn visit_expr_path(&mut self, Node: &'ast syn::ExprPath) {
			if let Some(ID) = Node.path.get_ident() {
				match self.Names.iter().any(|Each| *Each == ID.to_string()) {
					true => self.Found = true,

					false => {},
				}
			}

			visit::visit_expr_path(self, Node);
		}
	}

	let mut Walker = Walker { Names, Found: false };

	Walker.visit_expr(E);

	Walker.Found
}

use syn::{
	Expr,
	visit::{self, Visit},
};
