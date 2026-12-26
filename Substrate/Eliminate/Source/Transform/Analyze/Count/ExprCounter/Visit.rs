//! # Eliminate::Transform::Analyze::Count::ExprCounter::Visit: the identifier-counting walk

impl<'ast> Visit<'ast> for Struct<'ast> {

	fn visit_expr_path(&mut self, Node:&'ast syn::ExprPath) {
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

	fn visit_expr_macro(&mut self, Node:&'ast syn::ExprMacro) {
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

	fn visit_stmt_macro(&mut self, Node:&'ast syn::StmtMacro) {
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

	fn visit_block(&mut self, Node:&'ast syn::Block) {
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

			self.visit_stmt(Statement);
		}
	}

	fn visit_expr_closure(&mut self, Node:&'ast syn::ExprClosure) {
		match super::super::Closure_Shadows::Fn(Node, self.Target) {
			true => {},

			false => {
				let Before = self.Count;

				visit_expr_closure(self, Node);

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
	fn visit_expr_async(&mut self, Node:&'ast syn::ExprAsync) {
		let Before = self.Count;

		visit_expr_async(self, Node);

		match self.Count > Before {
			true => {
				self.InClosure = true;

				self.InMove = true;
			},

			false => {},
		}
	}

	fn visit_expr_for_loop(&mut self, Node:&'ast syn::ExprForLoop) {
		let Saved = self.InsideLoop;

		self.InsideLoop = true;

		visit_expr_for_loop(self, Node);

		self.InsideLoop = Saved;
	}

	fn visit_expr_while(&mut self, Node:&'ast syn::ExprWhile) {
		let Saved = self.InsideLoop;

		self.InsideLoop = true;

		visit_expr_while(self, Node);

		self.InsideLoop = Saved;
	}

	fn visit_expr_loop(&mut self, Node:&'ast syn::ExprLoop) {
		let Saved = self.InsideLoop;

		self.InsideLoop = true;

		visit_expr_loop(self, Node);

		self.InsideLoop = Saved;
	}
}

use syn::{
	Pat,
	Stmt,
	visit::{
		Visit,
		visit_block,
		visit_expr_async,
		visit_expr_closure,
		visit_expr_for_loop,
		visit_expr_loop,
		visit_expr_while,
	},
};

use super::Struct;
