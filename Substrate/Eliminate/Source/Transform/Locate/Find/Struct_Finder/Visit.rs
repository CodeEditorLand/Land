//! # Eliminate::Transform::Locate::Find::Struct_Finder::Visit: walk a statement for one read

impl<'a, 'ast> Visit<'ast> for FindStruct_Finder<'a> {
	fn visit_expr(&mut self, Node: &'ast Expr) {
		match self.Found {
			Some(_) => return,

			None => {},
		}

		match Node {
			Expr::Path(Path) => {
				match Path.qself.is_none() {
					true => {
						match Path.path.get_ident() {
							Some(Identifier) => {
								match Identifier == self.Target {
									true => {
										self.Found = Some(Located {
											Borrow: self.InBorrow,

											Literal: false,

											Macro: false,

											MacroPrefix: false,

											MacroPath: None,

											Operand: self.InIndexBase,

											Shorthand: false,

											Span: Identifier.span(),

											Wrap: self.InOperand
												&& Paren::Need(
													self.Initializer,
												),
										});

										return;
									},

									false => {},
								}
							},

							None => {},
						}
					},

					false => {},
				}
			},

			Expr::Macro(Mac) => {
				match super::super::Is_Quote::Fn(&Mac.mac) {
					true => return,

					false => {},
				}

				self.MacroName = super::MacroName::Fn(&Mac.mac);

				match self.Search_Tokens(&Mac.mac.tokens) {
					true => return,

					false => {},
				}
			},

			_ => {},
		}

		match Node {
			Expr::Binary(Binary) => {
				let Saved = self.InOperand;

				self.InOperand = true;

				self.visit_expr(&Binary.left);

				match self.Found {
					Some(_) => {},

					None => self.visit_expr(&Binary.right),
				}

				self.InOperand = Saved;
			},

			Expr::Unary(Unary) => {
				let Saved = self.InOperand;

				let SavedBorrow = self.InBorrow;

				self.InOperand = true;

				self.InBorrow = matches!(Unary.op, syn::UnOp::Deref(_));

				self.visit_expr(&Unary.expr);

				self.InOperand = Saved;

				self.InBorrow = SavedBorrow;
			},

			Expr::Reference(Reference) => {
				let Saved = self.InOperand;

				let SavedBorrow = self.InBorrow;

				self.InOperand = true;

				self.InBorrow = true;

				self.visit_expr(&Reference.expr);

				self.InOperand = Saved;

				self.InBorrow = SavedBorrow;
			},

			Expr::Try(Try) => {
				let Saved = self.InOperand;

				self.InOperand = true;

				self.visit_expr(&Try.expr);

				self.InOperand = Saved;
			},

			Expr::Await(Await) => {
				let Saved = self.InOperand;

				self.InOperand = true;

				self.visit_expr(&Await.base);

				self.InOperand = Saved;
			},

			Expr::Cast(Cast) => {
				let Saved = self.InOperand;

				self.InOperand = true;

				self.visit_expr(&Cast.expr);

				self.InOperand = Saved;
			},

			Expr::Field(Field) => {
				let Saved = self.InOperand;

				let SavedBorrow = self.InBorrow;

				self.InOperand = true;

				self.InBorrow = true;

				self.visit_expr(&Field.base);

				self.InOperand = Saved;

				self.InBorrow = SavedBorrow;
			},

			Expr::Index(Index) => {
				let Saved = self.InOperand;

				let SavedBorrow = self.InBorrow;

				let SavedIndex = self.InIndexBase;

				self.InOperand = true;

				self.InBorrow = true;

				self.InIndexBase = true;

				self.visit_expr(&Index.expr);

				self.InOperand = Saved;

				self.InBorrow = SavedBorrow;

				self.InIndexBase = SavedIndex;

				match self.Found {
					Some(_) => {},

					None => {
						self.InOperand = false;

						self.InIndexBase = false;

						self.visit_expr(&Index.index);

						self.InOperand = Saved;

						self.InIndexBase = SavedIndex;
					},
				}
			},

			Expr::Call(Call) => {
				let Saved = self.InOperand;

				self.InOperand = true;

				self.visit_expr(&Call.func);

				self.InOperand = Saved;

				match self.Found {
					Some(_) => {},

					None => {
						self.InOperand = false;

						let SavedBorrow = self.InBorrow;

						self.InBorrow = false;

						for Argument in &Call.args {
							self.visit_expr(Argument);

							match self.Found {
								Some(_) => break,

								None => {},
							}
						}

						self.InOperand = Saved;

						self.InBorrow = SavedBorrow;
					},
				}
			},

			Expr::MethodCall(Call) => {
				let Saved = self.InOperand;

				let SavedBorrow = self.InBorrow;

				self.InOperand = true;

				self.InBorrow = true;

				self.visit_expr(&Call.receiver);

				self.InOperand = Saved;

				self.InBorrow = SavedBorrow;

				match self.Found {
					Some(_) => {},

					None => {
						self.InOperand = false;

						let SavedBorrow = self.InBorrow;

						self.InBorrow = false;

						for Argument in &Call.args {
							self.visit_expr(Argument);

							match self.Found {
								Some(_) => break,

								None => {},
							}
						}

						self.InOperand = Saved;

						self.InBorrow = SavedBorrow;
					},
				}
			},

			_ => {
				let Saved = self.InOperand;

				self.InOperand = false;

				visit::visit_expr(self, Node);

				self.InOperand = Saved;
			},
		}
	}

	/// A shorthand field (`Type { X }`) reads `X` as its value; the byte
	/// edit must add the colon so the replacement stays a field value.
	fn visit_field_value(&mut self, Node: &'ast syn::FieldValue) {
		match self.Found {
			Some(_) => return,

			None => {},
		}

		match Node.colon_token.is_none() {
			true => {
				match &Node.member {
					syn::Member::Named(Identifier) => {
						match Identifier == self.Target {
							true => {
								self.Found = Some(Located {
									Borrow: false,

									Literal: false,

									Macro: false,

									MacroPrefix: false,

									MacroPath: None,

									Operand: false,

									Shorthand: true,

									Span: Identifier.span(),

									Wrap: false,
								});

								return;
							},

							false => {},
						}
					},

					_ => {},
				}
			},

			false => {},
		}

		visit::visit_field_value(self, Node);
	}

	fn visit_block(&mut self, Block: &'ast syn::Block) {
		match Count::Block_Shadows::Fn(&Block.stmts, self.Target) {
			true => {},

			false => visit::visit_block(self, Block),
		}
	}

	fn visit_expr_closure(&mut self, Node: &'ast syn::ExprClosure) {
		match Count::Closure_Shadows::Fn(Node, self.Target) {
			true => {},

			false => visit::visit_expr_closure(self, Node),
		}
	}

	/// A macro statement (`format!(...)`, `dev_log!(...)`) reads the target
	/// through its token stream, which the AST visitor never walks.
	fn visit_stmt_macro(&mut self, Node: &'ast syn::StmtMacro) {
		match self.Found {
			Some(_) => return,

			None => {},
		}

		match super::super::Is_Quote::Fn(&Node.mac) {
			true => return,

			false => {},
		}

		self.MacroName = super::MacroName::Fn(&Node.mac);

		self.Search_Tokens(&Node.mac.tokens);
	}

	/// A `match` arm whose pattern binds the target reads the inner binding,
	/// not the outer one, in its body.
	fn visit_arm(&mut self, Node: &'ast syn::Arm) {
		match self.Found {
			Some(_) => return,

			None => {},
		}

		match Count::Pat_Binds::Fn(&Node.pat, self.Target) {
			true => {},

			false => visit::visit_arm(self, Node),
		}
	}

	/// An `if let` condition whose pattern binds the target shadows the
	/// then-branch; the scrutinee is still evaluated in the outer scope and
	/// the else-branch is outside the binding's scope.
	fn visit_expr_if(&mut self, Node: &'ast syn::ExprIf) {
		match self.Found {
			Some(_) => return,

			None => {},
		}

		let Bound = self.visit_condition(&Node.cond);

		match self.Found {
			Some(_) => return,

			None => {},
		}

		match Bound {
			true => {},

			false => self.visit_block(&Node.then_branch),
		}

		match self.Found {
			Some(_) => return,

			None => {},
		}

		if let Some((_, Alt)) = &Node.else_branch {
			self.visit_expr(&**Alt);
		}
	}

	/// A `for` pattern that binds the target shadows the loop body; the
	/// iterable is still evaluated in the outer scope.
	fn visit_expr_for_loop(&mut self, Node: &'ast syn::ExprForLoop) {
		match self.Found {
			Some(_) => return,

			None => {},
		}

		match Count::Pat_Binds::Fn(&Node.pat, self.Target) {
			true => self.visit_expr(&*Node.expr),

			false => visit::visit_expr_for_loop(self, Node),
		}
	}

	/// A `while let` condition whose pattern binds the target shadows the
	/// rest of the condition and the loop body; the scrutinee is still
	/// evaluated in the outer scope.
	fn visit_expr_while(&mut self, Node: &'ast syn::ExprWhile) {
		match self.Found {
			Some(_) => return,

			None => {},
		}

		let Bound = self.visit_condition(&Node.cond);

		match (Bound, self.Found.is_some()) {
			(true, _) => {},

			(false, true) => {},

			(false, false) => self.visit_block(&Node.body),
		}
	}

	/// A block-level item is its own scope and cannot capture an outer local,
	/// so a name inside it never reads the outer binding.
	fn visit_item(&mut self, _Node: &'ast syn::Item) {}
}

impl<'a> FindStruct_Finder<'a> {
	/// Visit a condition in evaluation order. A `let` pattern's own binding
	/// shadows the rest of the chain, but its initialiser is still an outer
	/// read. Returns true when the target became bound in the condition.
	fn visit_condition<'ast>(&mut self, E: &'ast syn::Expr) -> bool {
		match E {
			syn::Expr::Let(Let) => {
				self.visit_expr(&Let.expr);

				Count::Pat_Binds::Fn(&Let.pat, self.Target)
			},

			syn::Expr::Binary(Binary)
				if matches!(Binary.op, syn::BinOp::And(_)) =>
			{
				let Bound = self.visit_condition(&Binary.left);

				match (Bound, self.Found.is_some()) {
					(true, _) => true,

					(false, false) => self.visit_condition(&Binary.right),

					(false, true) => false,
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

use proc_macro2::{Delimiter, Span, TokenStream, TokenTree};
use syn::{
	Expr,
	Stmt,
	visit::{self, Visit},
};

use crate::Transform::{
	Analyze::{Count, Live},
	Decide::Paren,
};
use super::{super::LocateFind as Located, FindStruct_Finder};
