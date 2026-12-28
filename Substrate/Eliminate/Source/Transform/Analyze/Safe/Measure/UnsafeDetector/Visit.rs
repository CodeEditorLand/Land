//! # Eliminate::Transform::Analyze::Safe::Measure::UnsafeDetector::Visit: the unsafe-block walk

impl<'ast> Visit<'ast> for Struct {

	fn visit_expr_unsafe(&mut self, _Node:&'ast syn::ExprUnsafe) {
		self.Found = true;
	}
}

use syn::visit::Visit;

use super::Struct;
