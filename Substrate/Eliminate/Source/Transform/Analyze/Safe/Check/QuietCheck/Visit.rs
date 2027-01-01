//! # Eliminate::Transform::Analyze::Safe::Check::QuietCheck::Visit: the quietness walk

impl<'ast> Visit<'ast> for CheckQuietCheck<'_> {

	fn visit_expr_assign(&mut self, Node:&'ast syn::ExprAssign) {
		match Mentions::Fn(&Node.left, self.Names) {
			true => {
				self.Quiet = false;

				return;
			},

			false => {},
		}

		visit::visit_expr_assign(self, Node);
	}

	fn visit_expr_binary(&mut self, Node:&'ast syn::ExprBinary) {
		match Node.op {
			syn::BinOp::AddAssign(_)

			| syn::BinOp::SubAssign(_)

			| syn::BinOp::MulAssign(_)

			| syn::BinOp::DivAssign(_)

			| syn::BinOp::RemAssign(_)

			| syn::BinOp::BitXorAssign(_)

			| syn::BinOp::BitAndAssign(_)

			| syn::BinOp::BitOrAssign(_)

			| syn::BinOp::ShlAssign(_)

			| syn::BinOp::ShrAssign(_) => {
				match Mentions::Fn(&Node.left, self.Names) {
					true => {
						self.Quiet = false;

						return;
					},

					false => {},
				}
			},

			_ => {},
		}

		visit::visit_expr_binary(self, Node);
	}

	fn visit_expr_method_call(&mut self, Node:&'ast syn::ExprMethodCall) {
		match Mentions::Fn(&Node.receiver, self.Names)

			&& !BorrowMethod::Fn(&Node.method.to_string())

		{
			true => {
				self.Quiet = false;

				return;
			},

			false => {},
		}

		visit::visit_expr_method_call(self, Node);
	}

	fn visit_expr_reference(&mut self, Node:&'ast syn::ExprReference) {
		match Node.mutability.is_some() && Mentions::Fn(&Node.expr, self.Names)

		{
			true => {
				self.Quiet = false;

				return;
			},

			false => {},
		}

		visit::visit_expr_reference(self, Node);
	}

	fn visit_pat_ident(&mut self, Node:&'ast syn::PatIdent) {
		match self.Names.iter().any(|Each| *Each == Node.ident.to_string()) {
			true => {
				self.Quiet = false;

				return;
			},

			false => {},
		}

		visit::visit_pat_ident(self, Node);
	}

	fn visit_macro(&mut self, Node:&'ast syn::Macro) {
		let Text = Node.tokens.to_string();

		match self.Names.iter().any(|Each| Text.contains(Each.as_str())) {
			true => {
				self.Quiet = false;

				return;
			},

			false => {},
		}

		visit::visit_macro(self, Node);
	}
}

use syn::visit::{self, Visit};

use crate::Transform::Analyze::Splice::BorrowMethod;

use super::{super::Mentions, CheckQuietCheck};
