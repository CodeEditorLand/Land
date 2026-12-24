//! # Eliminate::Transform::Analyze::Splice::Support::Effect::Effects::Visit: the effectful walk

impl<'ast> Visit<'ast> for Struct {
	fn visit_expr(&mut self, Node:&'ast Expr) {
		match self.Found {
			true => return,

			false => {},
		}

		match Effectful::Fn(Node) {
			true => self.Found = true,

			false => visit::visit_expr(self, Node),
		}
	}
}

use syn::Expr;
use syn::visit::{self, Visit};

use super::super::Effectful;

use super::Struct;
