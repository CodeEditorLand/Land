//! # Eliminate::Transform::Analyze::Splice::Support::Effect::Effects::Visit: the effectful walk

impl<'ast> Visit<'ast> for EffectEffects {
	fn visit_expr(&mut self, Node: &'ast Expr) {
		match self.Found {
			true => return,

			false => {},
		}

		match Effectful::Fn(Node) {
			true => self.Found = true,

			false => visit::visit_expr(self, Node),
		}
	}

	/// A statement macro expands to arbitrary code and can move or mutate a
	/// free variable, so no impure initialiser may cross it.
	fn visit_stmt_macro(&mut self, _Node: &'ast syn::StmtMacro) {
		self.Found = true;
	}
}

use syn::{
	Expr,
	visit::{self, Visit},
};

use super::{super::Effectful, EffectEffects};
