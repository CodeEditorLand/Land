//! # Eliminate::Transform::Analyze::Splice::Support::Await::AwaitFinder::Visit: the await walk

impl<'ast> Visit<'ast> for AwaitAwaitFinder {
	fn visit_expr_await(&mut self, Node: &'ast syn::ExprAwait) {
		self.Found = true;

		visit::visit_expr_await(self, Node);
	}
}

use syn::visit::{self, Visit};

use super::AwaitAwaitFinder;
