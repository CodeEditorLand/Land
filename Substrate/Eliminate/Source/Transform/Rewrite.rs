//! # Eliminate::Transform::Rewrite: the AST inliner
//!
//! ## Contract
//!
//! - `Fn(AST:&mut syn::File, Options:&Options::Struct) -> bool`: remove every
//!   eligible binding from the parsed file, inner blocks first, and report
//!   whether at least one binding was removed.
//! - `MUST` revisit a block until `Eligible::Fn` yields no removable binding
//!   (mechanism: `loop` in `Struct::Eliminate`).
//! - `MUST` process inner blocks before the block that contains them
//!   (mechanism: `visit_block_mut` recurses first).
//! - `MUST` substitute the first read only, and refuse an impure replacement in
//!   a borrowing position (mechanism: `Substitutor`).
//! - `MUST NOT` splice into a `quote!` or `quote_spanned!` token stream
//!   (mechanism: `Find::Is_Quote`).
//!
//! ## Limits
//!
//! - Does not render text; the caller unparses the mutated tree.
//! - Does not check that the rewritten tree still compiles beyond what the
//!   `Eligible` predicates state.
//! - Reports one `bool`; it does not say how many bindings moved.
//!
//! Implementation detail: `Substitute`, `Substitutor` and `IsTargetIdentifier`
//! are the replacement walk this file alone performs.

use proc_macro2::{Group, TokenStream, TokenTree};

use quote::{ToTokens, quote};

use syn::{
	Expr,
	Stmt,
	visit_mut::{self, VisitMut},
};

use crate::Options;

use super::{Count, Eligible, Live, Paren};

/// Remove every eligible binding from a parsed file, inner blocks first.
pub fn Fn(AST:&mut syn::File, Options:&Options::Struct) -> bool {

	let mut Rewriter = Struct { Changed:false, Options };

	syn::visit_mut::visit_file_mut(&mut Rewriter, AST);

	Rewriter.Changed || Top(AST, Options)
}

/// The transformer that removes single-use bindings.
struct Struct<'a> {

	/// True when at least one binding was removed.
	Changed:bool,

	Options:&'a Options::Struct,
}

impl<'a> VisitMut for Struct<'a> {

	fn visit_block_mut(&mut self, Block:&mut syn::Block) {
		// Bottom-up: the inner blocks are processed before this one.
		visit_mut::visit_block_mut(self, Block);

		self.Eliminate(Block);
	}
}

impl<'a> Struct<'a> {

	/// Remove bindings from one block until none is eligible.
	fn Eliminate(&mut self, Block:&mut syn::Block) {
		loop {
			let Candidates = Eligible::Fn(Block, self.Options);

			let mut Removed = false;

			for Each in &Candidates {
				let Done = {
					Substitute(
						&mut Block.stmts[Each.Candidate.StmtIndex + 1..],

						&Each.Candidate.Identifier,

						&Each.Candidate.Initializer,

						Each.Candidate.Type.as_ref(),
					)
				};

				match Done {
					true => {
						Block.stmts.remove(Each.Candidate.StmtIndex);

						self.Changed = true;

						Removed = true;

						break;
					},

					false => {},
				}
			}

			match Removed {
				true => {},

				false => break,
			}
		}
	}
}

/// Substitute the first read of `Target` in `Stmts` with `Replacement`.
fn Substitute(
	Stmts:&mut [Stmt],

	Target:&str,

	Replacement:&Expr,

	Type:Option<&syn::Type>,
) -> bool {

	let mut Visitor = Substitutor {
		InBorrowPosition:false,

		InOperandPosition:false,

		Replacement,

		Substituted:false,

		Target,

		Type,
	};

	for Statement in Stmts.iter_mut() {
		match Visitor.Substituted {
			true => break,

			false => {},
		}

		Visitor.visit_stmt_mut(Statement);
	}

	Visitor.Substituted
}

/// The visitor that replaces one identifier with one expression.
struct Substitutor<'a> {

	/// The identifier to replace.
	Target:&'a str,

	/// The expression that replaces it.
	Replacement:&'a Expr,

	/// True once the replacement has happened.
	Substituted:bool,

	/// True when the current position is an operand position (a binary or
	/// unary operand, a receiver, a field base, an index base, a callee, a
	/// `?` base, an await base, a cast base or a reference base), which
	/// decides whether the replacement is wrapped.
	InOperandPosition:bool,

	/// True when the current position borrows its value (a method receiver, a
	/// field or index base, a reference base or a deref): an impure
	/// replacement would be a temporary dropped before the borrow ends.
	InBorrowPosition:bool,

	/// The type annotation the binding carried, emitted around the
	/// replacement as a typed block so inference still resolves.
	Type:Option<&'a syn::Type>,
}

impl<'a> VisitMut for Substitutor<'a> {

	fn visit_expr_mut(&mut self, Node:&mut Expr) {
		match self.Substituted {
			true => return,

			false => {},
		}

		match IsTargetIdentifier(Node, self.Target) {
			true => {
				let Core = match self.Type {
					Some(Type) => Typed(self.Replacement, Type),

					None => self.Replacement.clone(),
				};

				*Node = match self.Type.is_none()
					&& self.InOperandPosition
					&& Paren::Need(self.Replacement)

				{
					true => {
						Expr::Paren(syn::ExprParen {
							attrs:vec![],

							expr:Box::new(Core),

							paren_token:Default::default(),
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
				match super::Find::Is_Quote(&Mac.mac) {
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
	fn visit_stmt_mut(&mut self, Node:&mut Stmt) {
		match self.Substituted {
			true => return,

			false => {},
		}

		match Node {
			Stmt::Macro(Mac) => {
				match super::Find::Is_Quote(&Mac.mac) {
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
	fn visit_field_value_mut(&mut self, Node:&mut syn::FieldValue) {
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
							Some(Type) => Typed(self.Replacement, Type),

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
	fn visit_block_mut(&mut self, Block:&mut syn::Block) {
		match Count::Block_Shadows(&Block.stmts, self.Target) {
			true => {},

			false => visit_mut::visit_block_mut(self, Block),
		}
	}

	// Skip a closure whose parameter shadows the target.
	fn visit_expr_closure_mut(&mut self, Node:&mut syn::ExprClosure) {
		match Count::Closure_Shadows(Node, self.Target) {
			true => {},

			false => visit_mut::visit_expr_closure_mut(self, Node),
		}
	}
}

impl<'a> Substitutor<'a> {

	/// Replace the target inside a macro token stream: an identifier token
	/// becomes the initialiser, and a `{Name}` format capture inside a string
	/// literal is renamed when the initialiser is a plain path or literal.
	fn Substitute_Tokens(&self, Tokens:&mut TokenStream) -> bool {
		let mut Out = TokenStream::new();

		let mut Replaced = false;

		for Tree in Tokens.clone() {
			match Tree.clone() {
				TokenTree::Ident(Identifier) => {
					match Identifier == self.Target {
						true => {
							(match self.Type {
								Some(Type) => Typed(self.Replacement, Type),

								None => {
									match Paren::Need(self.Replacement) {
										true => {
											Expr::Paren(syn::ExprParen {
												attrs:vec![],

												expr:Box::new(
													self.Replacement.clone(),
												),

												paren_token:Default::default(),
											})
										},

										false => self.Replacement.clone(),
									}
								},
							})
							.to_tokens(&mut Out);

							Replaced = true;
						},

						false => Tree.to_tokens(&mut Out),
					}
				},

				TokenTree::Group(Original) => {
					let mut Inner = Original.stream();

					match self.Substitute_Tokens(&mut Inner) {
						true => Replaced = true,

						false => {},
					}

					let mut New = Group::new(Original.delimiter(), Inner);

					New.set_span(Original.span());

					New.to_tokens(&mut Out);
				},

				TokenTree::Literal(Literal) => {
					let Text = Literal.to_string();

					match Live::Captures(&Text, self.Target) {
						true => {
							match matches!(
								self.Replacement,

								Expr::Path(_) | Expr::Lit(_)
							) {
								true => {
									let InitText = self
										.Replacement
										.to_token_stream()
										.to_string();

									let Renamed = Text
										.replace(
											&format!("{{{}}}", self.Target),

											&format!("{{{InitText}}}"),
										)
										.replace(
											&format!("{{{}:", self.Target),

											&format!("{{{InitText}:"),
										);

									match Renamed
										.parse::<proc_macro2::Literal>()

									{
										Ok(New) => {
											New.to_tokens(&mut Out);

											Replaced = true;
										},

										Err(_) => Tree.to_tokens(&mut Out),
									}
								},

								false => Tree.to_tokens(&mut Out),
							}
						},

						false => Tree.to_tokens(&mut Out),
					}
				},

				_ => Tree.to_tokens(&mut Out),
			}
		}

		match Replaced {
			true => {
				*Tokens = Out;

				true
			},

			false => false,
		}
	}
}

/// Wrap a replacement in a typed block `{ let Eliminated: T = <init>;
/// Eliminated }` so the binding's annotation still selects generic inference
/// at the use site.
fn Typed(Replacement:&Expr, Type:&syn::Type) -> Expr {

	let Identifier =
		syn::Ident::new("Eliminated", proc_macro2::Span::call_site());

	syn::parse2(quote!({
		let #Identifier: #Type = #Replacement;

		#Identifier
	}))
	.expect("typed block")
}

/// Whether the expression is a bare path naming the target.
fn IsTargetIdentifier(E:&Expr, Target:&str) -> bool {

	match E {
		Expr::Path(Path) => {
			match Path.qself.is_none() {
				true => {
					match Path.path.get_ident() {
						Some(Identifier) => Identifier == Target,

						None => false,
					}
				},

				false => false,
			}
		},

		_ => false,
	}
}

/// Inline a private top-level `const` used once in the file, or report none.
fn Top(AST:&mut syn::File, Options:&Options::Struct) -> bool {

	for Index in 0..AST.items.len() {
		let syn::Item::Const(Const) = &AST.items[Index] else {
			continue;
		};

		match &Const.vis {
			syn::Visibility::Inherited => {},

			_ => continue,
		}

		match !Options.InlineComments && !Const.attrs.is_empty() {
			true => continue,

			false => {},
		}

		match !Const.generics.params.is_empty() {
			true => continue,

			false => {},
		}

		let Name = Const.ident.to_string();

		match Name == "Eliminated" {
			true => continue,

			false => {},
		}

		let Rendered = prettyplease::unparse(AST);

		match super::PreservePass::Occurrences(&Rendered, &Name) {
			1 => {},

			_ => continue,
		}

		match super::Safe::Fn(&Const.expr, Options.MaxSize) {
			true => {},

			false => continue,
		}

		let Type = (*Const.ty).clone();

		let Init = (*Const.expr).clone();

		let mut Replacer = Replacer {
			Name:Name.clone(),

			Replacement:{
				let Eliminated:Expr = syn::parse_quote!({
					let Eliminated: #Type = #Init;

					Eliminated
				});

				Eliminated
			},

			Done:false,
		};

		syn::visit_mut::visit_file_mut(&mut Replacer, AST);

		match Replacer.Done {
			true => {
				AST.items.remove(Index);

				return true;
			},

			false => continue,
		}
	}

	false
}

/// The visitor that replaces the const's single read with its typed block.
struct Replacer {

	/// The const's name.
	Name:String,

	/// The typed block that replaces the read.
	Replacement:Expr,

	/// True once the read has been replaced.
	Done:bool,
}

impl VisitMut for Replacer {

	fn visit_expr_mut(&mut self, Node:&mut Expr) {
		match self.Done {
			true => return,

			false => {},
		}

		match IsTargetIdentifier(Node, &self.Name) {
			true => {
				*Node = self.Replacement.clone();

				self.Done = true;

				return;
			},

			false => {},
		}

		visit_mut::visit_expr_mut(self, Node);
	}
}
