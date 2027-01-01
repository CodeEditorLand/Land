//! # Eliminate::Transform::Apply::Rewrite::Replacer::VisitMut: replace one expression

impl VisitMut for RewriteReplacer {

	fn visit_expr_mut(&mut self, Node:&mut Expr) {
		match self.Done {
			true => return,

			false => {},
		}

		match IsTargetIdentifier::Fn(Node, &self.Name) {
			true => {
				*Node = self.Replacement.clone();

				self.Done = true;

				return;
			},

			false => {},
		}

		visit_mut::visit_expr_mut(self, Node);
	}
}

use syn::{
	Expr,
	visit_mut::{self, VisitMut},
};

use super::{super::IsTargetIdentifier, RewriteReplacer};
