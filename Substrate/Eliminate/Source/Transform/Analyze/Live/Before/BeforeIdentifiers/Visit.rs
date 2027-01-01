//! # Eliminate::Transform::Analyze::Live::Before::BeforeIdentifiers::Visit: the pre-read identifier walk

impl<'ast> Visit<'ast> for BeforeBeforeIdentifiers {

	// Arithmetic operands read or borrow; they do not move or collide.
	// An assignment's place is evaluated before its right-hand side and
	// borrows or mutates the base, so it must be walked.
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
				syn::visit::visit_expr_binary(self, Node);
			},

			_ => {},
		}
	}

	fn visit_expr_unary(&mut self, Node:&'ast syn::ExprUnary) {
		match Node.op {
			syn::UnOp::Deref(_) => {
				syn::visit::visit_expr_unary(self, Node);
			},

			_ => {},
		}
	}

	fn visit_expr_path(&mut self, Node:&'ast syn::ExprPath) {
		match Node.qself.is_none() {
			true => {
				match Node.path.get_ident() {
					Some(Identifier) => {
						let End = Node.span().end();

						match (End.line, End.column) <= self.Read {
							true => {
								PushName::Fn(
									&Identifier.to_string(),

									&mut self.Names,
								)
							},

							false => {},
						}
					},

					None => {},
				}
			},

			false => {},
		}

		syn::visit::visit_expr_path(self, Node);
	}

	fn visit_expr_macro(&mut self, Node:&'ast syn::ExprMacro) {
		CollectBefore::Fn(&Node.mac.tokens, self.Read, &mut self.Names);
	}

	fn visit_stmt_macro(&mut self, Node:&'ast syn::StmtMacro) {
		CollectBefore::Fn(&Node.mac.tokens, self.Read, &mut self.Names);
	}
}

use syn::{spanned::Spanned, visit::Visit};

use crate::Transform::Analyze::Live::Collect::PushName;

use super::{super::CollectBefore, BeforeBeforeIdentifiers};
