//! # Eliminate::Transform::Analyze::Safe::Measure::NodeCounter::Visit: the node-counting walk

impl<'ast> Visit<'ast> for Struct {

	fn visit_expr(&mut self, Node:&'ast Expr) {
		self.Count += 1;

		visit_expr(self, Node);
	}
}

use syn::{
	Expr,
	visit::{Visit, visit_expr},
};

use super::Struct;
