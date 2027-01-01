//! # Eliminate::Transform::Analyze::Live::Move::MoveDetector::Borrowed: visit a borrowed operand

impl<'ast> MoveMoveDetector<'ast> {

	/// Visit a borrowed operand: a bare path, field or index chain borrows its
	/// base, while a call or method call inside it is still evaluated and its
	/// arguments may move the target.
	pub(super) fn Borrowed(&mut self, E:&'ast Expr) {
		match self.Found {
			true => return,

			false => {},
		}

		match E {
			Expr::Path(_) => {},

			Expr::Field(Field) => self.Borrowed(&Field.base),

			Expr::Index(Index) => {
				self.Borrowed(&Index.expr);

				self.visit_expr(&Index.index);
			},

			Expr::Paren(Inner) => self.Borrowed(&Inner.expr),

			Expr::MethodCall(Call) => {
				match BorrowMethod::Fn(&Call.method.to_string()) {
					true => self.Borrowed(&Call.receiver),

					false => self.visit_expr(&Call.receiver),
				}

				for Argument in &Call.args {
					self.visit_expr(Argument);
				}
			},

			Expr::Call(Call) => {
				match &*Call.func {
					Expr::Path(_) => {},

					Other => self.visit_expr(Other),
				}

				for Argument in &Call.args {
					self.visit_expr(Argument);
				}
			},

			Expr::Try(Try) => self.Borrowed(&Try.expr),

			Expr::Await(Await) => self.Borrowed(&Await.base),

			Expr::Unary(Unary) => {
				match Unary.op {
					syn::UnOp::Deref(_) => self.Borrowed(&Unary.expr),

					_ => self.visit_expr(E),
				}
			},

			Expr::Reference(Reference) => self.Borrowed(&Reference.expr),

			_ => self.visit_expr(E),
		}
	}
}

use syn::{Expr, visit::Visit};

use crate::Transform::Analyze::Splice::BorrowMethod;

use super::MoveMoveDetector;
