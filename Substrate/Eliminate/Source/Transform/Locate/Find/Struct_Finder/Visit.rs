//! # Eliminate::Transform::Locate::Find::Struct_Finder::Visit: walk a statement for one read

use proc_macro2::{Delimiter, Span, TokenStream, TokenTree};
use syn::{
	Expr,
	Stmt,
	visit::{self, Visit},
};

use crate::Transform::Analyze::{Count, Live};
use crate::Transform::Decide::Paren;

use super::super::Struct as Located;

use super::Struct;

impl<'a, 'ast> Visit<'ast> for Struct<'a> {
	fn visit_expr(&mut self, Node:&'ast Expr) {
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
											Borrow:self.InBorrow,

											Literal:false,

											Macro:false,

											MacroPath:None,

											Shorthand:false,

											Span:Identifier.span(),

											Wrap:self.InOperand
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

				self.InOperand = true;

				self.InBorrow = true;

				self.visit_expr(&Index.expr);

				self.InOperand = Saved;

				self.InBorrow = SavedBorrow;

				match self.Found {
					Some(_) => {},

					None => {
						self.InOperand = false;

						self.visit_expr(&Index.index);

						self.InOperand = Saved;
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
	fn visit_field_value(&mut self, Node:&'ast syn::FieldValue) {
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
									Borrow:false,

									Literal:false,

									Macro:false,

									MacroPath:None,

									Shorthand:true,

									Span:Identifier.span(),

									Wrap:false,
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

	fn visit_block(&mut self, Block:&'ast syn::Block) {
		match Count::Block_Shadows::Fn(&Block.stmts, self.Target) {
			true => {},

			false => visit::visit_block(self, Block),
		}
	}

	fn visit_expr_closure(&mut self, Node:&'ast syn::ExprClosure) {
		match Count::Closure_Shadows::Fn(Node, self.Target) {
			true => {},

			false => visit::visit_expr_closure(self, Node),
		}
	}

	/// A macro statement (`format!(...)`, `dev_log!(...)`) reads the target
	/// through its token stream, which the AST visitor never walks.
	fn visit_stmt_macro(&mut self, Node:&'ast syn::StmtMacro) {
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
}
