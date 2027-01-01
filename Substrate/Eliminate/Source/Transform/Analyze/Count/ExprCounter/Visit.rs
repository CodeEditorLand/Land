//! # Eliminate::Transform::Analyze::Count::ExprCounter::Visit: the identifier-counting walk

impl<'ast> Visit<'ast> for CountExprCounter<'ast> {
	fn visit_expr_path(&mut self, Node: &'ast syn::ExprPath) {
		match Node.path.get_ident() {
			Some(Identifier) => {
				match Identifier == self.Target {
					true => {
						self.Count += 1;

						match self.InsideLoop {
							true => self.InLoop = true,

							false => {},
						}
					},

					false => {},
				}
			},

			None => {},
		}
	}

	fn visit_expr_macro(&mut self, Node: &'ast syn::ExprMacro) {
		let Found = super::super::CountIdentifiersInTokenStream::Fn(
			&Node.mac.tokens,
			self.Target,
		);

		match Found > 0 {
			true => {
				self.Count += Found;

				match self.InsideLoop {
					true => self.InLoop = true,

					false => {},
				}
			},

			false => {},
		}
	}

	fn visit_stmt_macro(&mut self, Node: &'ast syn::StmtMacro) {
		let Found = super::super::CountIdentifiersInTokenStream::Fn(
			&Node.mac.tokens,
			self.Target,
		);

		match Found > 0 {
			true => {
				self.Count += Found;

				match self.InsideLoop {
					true => self.InLoop = true,

					false => {},
				}
			},

			false => {},
		}
	}

	fn visit_block(&mut self, Node: &'ast syn::Block) {
		// A block-level item is in scope for the whole block, so its shadow
		// applies to every statement, not only the ones after it.
		match Node.stmts.iter().any(|Each| {
			super::super::IsTopLevelShadow::Is_Item_Shadow(Each, self.Target)
		}) {
			true => return,

			false => {},
		}

		for Statement in &Node.stmts {
			match super::super::IsTopLevelShadow::Fn(Statement, self.Target) {
				true => {
					// The shadowing binding's initialiser reads the outer
					// binding; later statements read the inner one.
					if let Stmt::Local(Local) = Statement {
						if let Some(Init) = &Local.init {
							self.visit_expr(&Init.expr);
						}
					}

					return;
				},

				false => {},
			}

			// A block-level item is its own scope and cannot capture an outer
			// local, so a name inside it never reads the outer binding.
			match Statement {
				Stmt::Item(_) => continue,

				_ => {},
			}

			self.visit_stmt(Statement);
		}
	}

	/// A `match` arm whose pattern binds the target reads the inner binding,
	/// not the outer one, in its body.
	fn visit_arm(&mut self, Node: &'ast syn::Arm) {
		match super::super::Pat_Binds::Fn(&Node.pat, self.Target) {
			true => {},

			false => visit::visit_arm(self, Node),
		}
	}

	/// An `if let` condition whose pattern binds the target shadows the
	/// then-branch; the scrutinee is still evaluated in the outer scope and
	/// the else-branch is outside the binding's scope.
	fn visit_expr_if(&mut self, Node: &'ast syn::ExprIf) {
		let Bound = self.visit_condition(&Node.cond);

		match Bound {
			true => {},

			false => self.visit_block(&Node.then_branch),
		}

		if let Some((_, Alt)) = &Node.else_branch {
			self.visit_expr(&**Alt);
		}
	}

	fn visit_expr_closure(&mut self, Node: &'ast syn::ExprClosure) {
		match super::super::Closure_Shadows::Fn(Node, self.Target) {
			true => {},

			false => {
				let Before = self.Count;

				visit::visit_expr_closure(self, Node);

				match self.Count > Before {
					true => {
						self.InClosure = true;

						match Node.capture.is_some() {
							true => self.InMove = true,

							false => {},
						}
					},

					false => {},
				}
			},
		}
	}

	/// An `async` block captures like a closure: moving a read into it changes
	/// when the initialiser runs and what it moves.
	fn visit_expr_async(&mut self, Node: &'ast syn::ExprAsync) {
		let Before = self.Count;

		visit::visit_expr_async(self, Node);

		match self.Count > Before {
			true => {
				self.InClosure = true;

				self.InMove = true;
			},

			false => {},
		}
	}

	/// A `for` pattern that binds the target shadows the loop body; the
	/// iterable is still evaluated in the outer scope.
	fn visit_expr_for_loop(&mut self, Node: &'ast syn::ExprForLoop) {
		match super::super::Pat_Binds::Fn(&Node.pat, self.Target) {
			true => self.visit_expr(&*Node.expr),

			false => {
				let Saved = self.InsideLoop;

				self.InsideLoop = true;

				visit::visit_expr_for_loop(self, Node);

				self.InsideLoop = Saved;
			},
		}
	}

	/// A `while let` condition whose pattern binds the target shadows the
	/// rest of the condition and the loop body; the scrutinee is an outer
	/// read and is still evaluated on every iteration.
	fn visit_expr_while(&mut self, Node: &'ast syn::ExprWhile) {
		let Saved = self.InsideLoop;

		self.InsideLoop = true;

		let Bound = self.visit_condition(&Node.cond);

		match Bound {
			true => {},

			false => self.visit_block(&Node.body),
		}

		self.InsideLoop = Saved;
	}

	fn visit_expr_loop(&mut self, Node: &'ast syn::ExprLoop) {
		let Saved = self.InsideLoop;

		self.InsideLoop = true;

		visit::visit_expr_loop(self, Node);

		self.InsideLoop = Saved;
	}
}

impl<'ast> CountExprCounter<'ast> {
	/// Visit a condition in evaluation order. A `let` pattern's own binding
	/// shadows the rest of the chain, but its initialiser is still an outer
	/// read. Returns true when the target became bound in the condition.
	fn visit_condition(&mut self, E: &'ast syn::Expr) -> bool {
		match E {
			syn::Expr::Let(Let) => {
				self.visit_expr(&Let.expr);

				super::super::Pat_Binds::Fn(&Let.pat, self.Target)
			},

			syn::Expr::Binary(Binary)
				if matches!(Binary.op, syn::BinOp::And(_)) =>
			{
				let Bound = self.visit_condition(&Binary.left);

				match Bound {
					true => true,

					false => self.visit_condition(&Binary.right),
				}
			},

			syn::Expr::Paren(Inner) => self.visit_condition(&Inner.expr),

			_ => {
				self.visit_expr(E);

				false
			},
		}
	}
}

use syn::{
	Stmt,
	visit::{self, Visit},
};

use super::CountExprCounter;
