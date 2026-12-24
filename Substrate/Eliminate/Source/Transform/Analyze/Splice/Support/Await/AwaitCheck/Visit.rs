//! # Eliminate::Transform::Analyze::Splice::Support::Await::AwaitCheck::Visit: the unrelated-await walk

use syn::spanned::Spanned;
use syn::visit::{self, Visit};

use super::Struct;

impl<'ast> Visit<'ast> for Struct {
	fn visit_expr_await(&mut self, Node:&'ast syn::ExprAwait) {
		match self.Found {
			true => return,

			false => {},
		}

		let Base = Node.base.span();

		let Start = Base.start();

		let End = Base.end();

		let Contains = (Start.line, Start.column) <= self.Read.0
			&& (End.line, End.column) >= self.Read.1;

		match Contains {
			true => visit::visit_expr_await(self, Node),

			false => self.Found = true,
		}
	}
}
