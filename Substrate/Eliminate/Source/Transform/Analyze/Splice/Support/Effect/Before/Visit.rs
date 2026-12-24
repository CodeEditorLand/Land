//! # Eliminate::Transform::Analyze::Splice::Support::Effect::Before::Visit: the pre-read effect walk

impl<'ast> Visit<'ast> for Struct {
	fn visit_expr(&mut self, Node:&'ast Expr) {
		match self.Found {
			true => return,

			false => {},
		}

		match Effectful::Fn(Node) {
			true => {
				let End = Node.span().end();

				match (End.line, End.column) <= self.Read {
					true => {
						self.Found = true;

						return;
					},

					false => {},
				}
			},

			false => {},
		}

		visit::visit_expr(self, Node);
	}
}

use syn::Expr;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

use super::super::Effectful;

use super::Struct;
