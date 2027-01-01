//! # Eliminate::Transform::Apply::Rewrite::Substitutor::VisitMut: the replacement walk

impl<'a> VisitMut for RewriteSubstitutor<'a> {
	fn visit_expr_mut(&mut self, Node: &mut Expr) {
		match self.Substituted {
			true => return,

			false => {},
		}

		match IsTargetIdentifier::Fn(Node, self.Target) {
			true => {
				let Core = match self.Type {
					Some(Type) => Typed::Fn(self.Replacement, Type),

					None => self.Replacement.clone(),
				};

				*Node = match self.Type.is_none()
					&& self.InOperandPosition
					&& Paren::Need(self.Replacement)
				{
					true => {
						Expr::Paren(syn::ExprParen {
							attrs: vec![],

							expr: Box::new(Core),

							paren_token: Default::default(),
						})
					},

					false => Core,
				};

				self.Substituted = true;

				return;
			},

			false => {},
		}

		// Propagate the binary-operand context to the children.
		match Node {
			Expr::Binary(Binary) => {
				let Saved = self.InOperandPosition;

				self.InOperandPosition = true;

				self.visit_expr_mut(&mut Binary.left);

				match self.Substituted {
					true => {},

					false => self.visit_expr_mut(&mut Binary.right),
				}

				self.InOperandPosition = Saved;
			},

			Expr::Unary(Unary) => {
				let Saved = self.InOperandPosition;

				let SavedBorrow = self.InBorrowPosition;

				self.InOperandPosition = true;

				self.InBorrowPosition = matches!(Unary.op, syn::UnOp::Deref(_));

				self.visit_expr_mut(&mut Unary.expr);

				self.InOperandPosition = Saved;

				self.InBorrowPosition = SavedBorrow;
			},

			Expr::Reference(Reference) => {
				let Saved = self.InOperandPosition;

				let SavedBorrow = self.InBorrowPosition;

				self.InOperandPosition = true;

				self.InBorrowPosition = true;

				self.visit_expr_mut(&mut Reference.expr);

				self.InOperandPosition = Saved;

				self.InBorrowPosition = SavedBorrow;
			},

			Expr::Try(Try) => {
				let Saved = self.InOperandPosition;

				self.InOperandPosition = true;

				self.visit_expr_mut(&mut Try.expr);

				self.InOperandPosition = Saved;
			},

			Expr::Await(Await) => {
				let Saved = self.InOperandPosition;

				self.InOperandPosition = true;

				self.visit_expr_mut(&mut Await.base);

				self.InOperandPosition = Saved;
			},

			Expr::Cast(Cast) => {
				let Saved = self.InOperandPosition;

				self.InOperandPosition = true;

				self.visit_expr_mut(&mut Cast.expr);

				self.InOperandPosition = Saved;
			},

			Expr::Field(Field) => {
				let Saved = self.InOperandPosition;

				let SavedBorrow = self.InBorrowPosition;

				self.InOperandPosition = true;

				self.InBorrowPosition = true;

				self.visit_expr_mut(&mut Field.base);

				self.InOperandPosition = Saved;

				self.InBorrowPosition = SavedBorrow;
			},

			Expr::Index(Index) => {
				let Saved = self.InOperandPosition;

				let SavedBorrow = self.InBorrowPosition;

				self.InOperandPosition = true;

				self.InBorrowPosition = true;

				self.visit_expr_mut(&mut Index.expr);

				self.InOperandPosition = Saved;

				self.InBorrowPosition = SavedBorrow;

				match self.Substituted {
					true => {},

					false => {
						self.InOperandPosition = false;

						self.visit_expr_mut(&mut Index.index);

						self.InOperandPosition = Saved;
					},
				}
			},

			Expr::Call(Call) => {
				let Saved = self.InOperandPosition;

				self.InOperandPosition = true;

				self.visit_expr_mut(&mut Call.func);

				self.InOperandPosition = Saved;

				match self.Substituted {
					true => {},

					false => {
						self.InOperandPosition = false;

						let SavedBorrow = self.InBorrowPosition;

						self.InBorrowPosition = false;

						for Argument in &mut Call.args {
							self.visit_expr_mut(Argument);

							match self.Substituted {
								true => break,

								false => {},
							}
						}

						self.InOperandPosition = Saved;

						self.InBorrowPosition = SavedBorrow;
					},
				}
			},

			Expr::MethodCall(Call) => {
				let Saved = self.InOperandPosition;

				let SavedBorrow = self.InBorrowPosition;

				self.InOperandPosition = true;

				self.InBorrowPosition = true;

				self.visit_expr_mut(&mut Call.receiver);

				self.InOperandPosition = Saved;

				self.InBorrowPosition = SavedBorrow;

				match self.Substituted {
					true => {},

					false => {
						self.InOperandPosition = false;

						let SavedBorrow = self.InBorrowPosition;

						self.InBorrowPosition = false;

						for Argument in &mut Call.args {
							self.visit_expr_mut(Argument);

							match self.Substituted {
								true => break,

								false => {},
							}
						}

						self.InOperandPosition = Saved;

						self.InBorrowPosition = SavedBorrow;
					},
				}
			},

			Expr::Macro(Mac) => {
				match crate::Transform::Locate::Find::Is_Quote::Fn(&Mac.mac) {
					true => return,

					false => {},
				}

				let mut Tokens = Mac.mac.tokens.clone();

				match self.Substitute_Tokens(&mut Tokens) {
					true => {
						Mac.mac.tokens = Tokens;

						self.Substituted = true;
					},

					false => {},
				}
			},

			_ => {
				let Saved = self.InOperandPosition;

				self.InOperandPosition = false;

				visit_mut::visit_expr_mut(self, Node);

				self.InOperandPosition = Saved;
			},
		}
	}

	/// A macro invocation reads the target through its token stream, which the
	/// AST visitor never walks: substitute the token and mark the pass done.
	fn visit_stmt_mut(&mut self, Node: &mut Stmt) {
		match self.Substituted {
			true => return,

			false => {},
		}

		match Node {
			Stmt::Macro(Mac) => {
				match crate::Transform::Locate::Find::Is_Quote::Fn(&Mac.mac) {
					true => return,

					false => {},
				}

				let mut Tokens = Mac.mac.tokens.clone();

				match self.Substitute_Tokens(&mut Tokens) {
					true => {
						Mac.mac.tokens = Tokens;

						self.Substituted = true;
					},

					false => {},
				}
			},

			_ => visit_mut::visit_stmt_mut(self, Node),
		}
	}

	/// A shorthand field (`Type { X }`) renders as `X` alone while its
	/// colon is absent; replacing its value must add the colon so the
	/// replacement is not dropped when the struct is rendered.
	fn visit_field_value_mut(&mut self, Node: &mut syn::FieldValue) {
		match self.Substituted {
			true => return,

			false => {},
		}

		match Node.colon_token.is_none() {
			true => {
				let Matches = match &Node.member {
					syn::Member::Named(Identifier) => Identifier == self.Target,

					_ => false,
				};

				match Matches {
					true => {
						Node.colon_token = Some(Default::default());

						Node.expr = match self.Type {
							Some(Type) => Typed::Fn(self.Replacement, Type),

							None => self.Replacement.clone(),
						};

						self.Substituted = true;

						return;
					},

					false => {},
				}
			},

			false => {},
		}

		visit_mut::visit_field_value_mut(self, Node);
	}

	// Skip an inner block that shadows the target, mirroring the count.
	fn visit_block_mut(&mut self, Block: &mut syn::Block) {
		match Count::Block_Shadows::Fn(&Block.stmts, self.Target) {
			true => {},

			false => visit_mut::visit_block_mut(self, Block),
		}
	}

	// Skip a closure whose parameter shadows the target.
	fn visit_expr_closure_mut(&mut self, Node: &mut syn::ExprClosure) {
		match Count::Closure_Shadows::Fn(Node, self.Target) {
			true => {},

			false => visit_mut::visit_expr_closure_mut(self, Node),
		}
	}

	// Skip a match arm whose pattern binds the target: its body reads the
	// inner binding, not the outer one.
	fn visit_arm_mut(&mut self, Node: &mut syn::Arm) {
		match self.Substituted {
			true => return,

			false => {},
		}

		match Count::Pat_Binds::Fn(&Node.pat, self.Target) {
			true => {},

			false => visit_mut::visit_arm_mut(self, Node),
		}
	}

	// Visit the scrutinee of an `if let` in the outer scope, then skip the
	// then-branch when the pattern binds the target; the else-branch is
	// outside the binding's scope.
	fn visit_expr_if_mut(&mut self, Node: &mut syn::ExprIf) {
		match self.Substituted {
			true => return,

			false => {},
		}

		let Bound = self.visit_condition_mut(&mut Node.cond);

		match self.Substituted {
			true => return,

			false => {},
		}

		match Bound {
			true => {},

			false => self.visit_block_mut(&mut Node.then_branch),
		}

		match self.Substituted {
			true => return,

			false => {},
		}

		if let Some((_, Alt)) = &mut Node.else_branch {
			self.visit_expr_mut(&mut **Alt);
		}
	}

	// Skip a `for` body whose pattern binds the target; the iterable is still
	// evaluated in the outer scope.
	fn visit_expr_for_loop_mut(&mut self, Node: &mut syn::ExprForLoop) {
		match self.Substituted {
			true => return,

			false => {},
		}

		match Count::Pat_Binds::Fn(&Node.pat, self.Target) {
			true => self.visit_expr_mut(&mut *Node.expr),

			false => visit_mut::visit_expr_for_loop_mut(self, Node),
		}
	}

	// Visit the scrutinee of a `while let` in the outer scope and skip the
	// loop body when the pattern binds the target.
	fn visit_expr_while_mut(&mut self, Node: &mut syn::ExprWhile) {
		match self.Substituted {
			true => return,

			false => {},
		}

		let Bound = self.visit_condition_mut(&mut Node.cond);

		match (Bound, self.Substituted) {
			(true, _) => {},

			(false, true) => {},

			(false, false) => self.visit_block_mut(&mut Node.body),
		}
	}

	// A block-level item is its own scope and cannot capture an outer local,
	// so a name inside it never reads the outer binding.
	fn visit_item_mut(&mut self, _Node: &mut syn::Item) {}
}

impl<'a> RewriteSubstitutor<'a> {
	// Visit a condition in evaluation order. A `let` pattern's own binding
	// shadows the rest of the chain, but its initialiser is still an outer
	// read. Returns true when the target became bound in the condition.
	fn visit_condition_mut(&mut self, E: &mut syn::Expr) -> bool {
		match E {
			syn::Expr::Let(Let) => {
				self.visit_expr_mut(&mut Let.expr);

				Count::Pat_Binds::Fn(&Let.pat, self.Target)
			},

			syn::Expr::Binary(Binary)
				if matches!(Binary.op, syn::BinOp::And(_)) =>
			{
				let Bound = self.visit_condition_mut(&mut Binary.left);

				match (Bound, self.Substituted) {
					(true, _) => true,

					(false, false) => {
						self.visit_condition_mut(&mut Binary.right)
					},

					(false, true) => false,
				}
			},

			syn::Expr::Paren(Inner) => {
				self.visit_condition_mut(&mut Inner.expr)
			},

			_ => {
				self.visit_expr_mut(E);

				false
			},
		}
	}
}

use proc_macro2::{Group, TokenStream, TokenTree};
use quote::{ToTokens, quote};
use syn::{
	Expr,
	Stmt,
	visit_mut::{self, VisitMut},
};

use crate::Transform::{
	Analyze::{Count, Live},
	Decide::Paren,
};
use super::{
	super::{IsTargetIdentifier, Typed},
	RewriteSubstitutor,
};
