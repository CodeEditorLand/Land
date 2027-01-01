//! # Eliminate::Transform::Analyze::Live::Move::MoveDetector::Visit: the move walk

impl<'ast> Visit<'ast> for MoveMoveDetector<'ast> {

	fn visit_expr_path(&mut self, Node:&'ast syn::ExprPath) {
		match self.Found {
			true => {},

			false => {
				match Node.qself.is_none() {
					true => {
						match Node.path.get_ident() {
							Some(Identifier) => {
								match Identifier == self.Target {
									true => self.Found = true,

									false => {},
								}
							},

							None => {},
						}
					},

					false => {},
				}
			},
		}
	}

	// `&Target` and `&mut Target` borrow rather than move, but a call argument
	// inside the borrow (`&f(Target)`) still moves the target.
	fn visit_expr_reference(&mut self, Node:&'ast syn::ExprReference) {
		match self.Found {
			true => {},

			false => self.Borrowed(&Node.expr),
		}
	}

	// Arithmetic operands read or borrow; with `SkipOperators` they do not
	// count as moves. Assignments are never skipped: their place is borrowed
	// or mutated, which still consumes the previous access.
	fn visit_expr_binary(&mut self, Node:&'ast syn::ExprBinary) {
		match self.SkipOperators {
			true => {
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
			},

			false => syn::visit::visit_expr_binary(self, Node),
		}
	}

	fn visit_expr_unary(&mut self, Node:&'ast syn::ExprUnary) {
		match self.SkipOperators {
			true => {},

			false => syn::visit::visit_expr_unary(self, Node),
		}
	}

	// A call's callee path is not a value that moves; only its arguments are.
	fn visit_expr_call(&mut self, Node:&'ast syn::ExprCall) {
		match self.Found {
			true => {},

			false => {
				for Argument in &Node.args {
					self.visit_expr(Argument);
				}
			},
		}
	}

	// A borrow-only method receiver is borrowed; any other receiver (a
	// consuming or mutating method) is visited so a move is seen. Arguments
	// are always evaluated and may move the target (`B.send(A).unwrap()`).
	fn visit_expr_method_call(&mut self, Node:&'ast syn::ExprMethodCall) {
		match self.Found {
			true => {},

			false => {
				match BorrowMethod::Fn(&Node.method.to_string()) {
					true => self.Borrowed(&Node.receiver),

					false => self.visit_expr(&Node.receiver),
				}

				for Argument in &Node.args {
					self.visit_expr(Argument);
				}
			},
		}
	}

	// A macro's token stream is opaque to the AST visitor, but a free name
	// mentioned there may be moved, borrowed or mutated by the expansion.
	// Treat every mention as a by-value use so an initialiser reading that
	// name is never moved across the macro.
	fn visit_expr_macro(&mut self, Node:&'ast syn::ExprMacro) {
		match self.SkipOperators {
			true => return,

			false => {},
		}

		match self.Found {
			true => {},

			false => {
				match crate::Transform::Analyze::Count::CountIdentifiersInTokenStream::Fn(
					&Node.mac.tokens,

					self.Target,
				) {
					0 => {},

					_ => self.Found = true,
				}
			},
		}
	}

	fn visit_stmt_macro(&mut self, Node:&'ast syn::StmtMacro) {
		match self.SkipOperators {
			true => return,

			false => {},
		}

		match self.Found {
			true => {},

			false => {
				match crate::Transform::Analyze::Count::CountIdentifiersInTokenStream::Fn(
					&Node.mac.tokens,

					self.Target,
				) {
					0 => {},

					_ => self.Found = true,
				}
			},
		}
	}
}

use syn::visit::Visit;

use crate::Transform::Analyze::Splice::BorrowMethod;

use super::MoveMoveDetector;
