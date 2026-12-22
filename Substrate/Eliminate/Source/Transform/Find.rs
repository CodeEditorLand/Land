//! # Eliminate::Transform::Find: where the one read sits in a statement
//!
//! ## Contract
//!
//! - `Struct`: the `Span` of the identifier token, and the flags `Wrap`
//!   (parenthesise the replacement), `Shorthand` (write `X: <init>`), `Literal`
//!   (a `{X}` format capture: the span covers the literal), `Borrow` (the read
//!   borrows, so an impure initialiser must not be spliced there) and `Macro`
//!   (the read sits inside a macro token stream, where only a literal or a bare
//!   path may be spliced).
//! - `Fn(Stmt:&Stmt, Target:&str, Initializer:&Expr) -> Option<Struct>`: locate
//!   the first read of `Target` in `Stmt`, or return `None`.
//! - `Is_Quote(Mac:&Macro) -> bool`: whether the macro is `quote!` or
//!   `quote_spanned!`, whose token stream is interpolation and never a splice
//!   site.
//! - `MUST` stop at the first match (mechanism: `Found` guard).
//! - `MUST` infer `Borrow` inside a macro token stream from the neighbouring
//!   tokens (`&`, `&mut`, `*`, `.`, `[`) because the AST visitor never walks
//!   those tokens (mechanism: `Borrowed`).
//! - `MUST` splice only a bare single-segment path into a `{X}` format capture:
//!   the capture grammar accepts an identifier, never a literal or a
//!   multi-segment path (mechanism: `Path.path.get_ident()`).
//! - `MUST` skip an inner block or closure that re-declares `Target`
//!   (mechanism: `Count::Block_Shadows`, `Count::Closure_Shadows`).
//!
//! ## Limits
//!
//! - Locates one read only; a second read is not reported.
//! - Does not decide eligibility or rewrite the statement.
//! - Does not descend into a `quote!` token stream.

use proc_macro2::{Delimiter, Span, TokenStream, TokenTree};

use syn::{
	Expr,
	Stmt,
	visit::{self, Visit},
};

use super::{Count, Live, Paren};

/// Where the one read sits, and whether its replacement must be wrapped.
#[derive(Debug, Clone)]
pub struct Struct {

	/// The span of the identifier token that is the read.
	pub Span:Span,

	/// True when the read sits in an operand position (a binary or unary
	/// operand, a receiver, a field base, an index base, a callee, a `?`
	/// base, an await base, a cast base or a reference base) and the
	/// initialiser must be parenthesised.
	pub Wrap:bool,

	/// True when the read is a shorthand struct field (`Type { X }`), whose
	/// replacement must be written `X: <init>` instead of a bare expression.
	pub Shorthand:bool,

	/// True when the read is a `{X}` format capture inside a string literal:
	/// the span covers the whole literal and the replacement is the literal
	/// text with the capture renamed.
	pub Literal:bool,

	/// True when the read sits in a borrowing position (a method receiver, a
	/// field or index base, a reference base or a deref): an impure
	/// initialiser must not be spliced there, or its temporary dies before
	/// the borrow does.
	pub Borrow:bool,

	/// True when the read sits inside a macro token stream: the macro's own
	/// expansion decides how it borrows or captures the value, so only a
	/// literal or a bare path may be spliced there.
	pub Macro:bool,

	/// The last path segment of the macro whose token stream holds the read,
	/// when `Macro` is true.
	pub MacroPath:Option<String>,
}

/// The first read of `Target` in `Stmt`, with its replacement's wrap rule.
pub fn Fn(Stmt:&Stmt, Target:&str, Initializer:&Expr) -> Option<Struct> {

	let mut Finder = Struct_Finder {
		Found:None,

		InBorrow:false,

		InOperand:false,

		Initializer,

		MacroName:None,

		Target,
	};

	Finder.visit_stmt(Stmt);

	Finder.Found
}

/// The visitor that locates one identifier occurrence.
struct Struct_Finder<'a> {

	/// The identifier name to locate.
	Target:&'a str,

	/// The initialiser that will replace the read, used for the wrap rule.
	Initializer:&'a Expr,

	/// The located read, once the visitor has found one.
	Found:Option<Struct>,

	/// True while the visitor is inside an operand position.
	InOperand:bool,

	/// True while the visitor is inside a borrowing position.
	InBorrow:bool,

	/// The last path segment of the macro whose tokens are being searched.
	MacroName:Option<String>,
}

impl<'a, 'ast> Visit<'ast> for Struct_Finder<'a> {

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
										self.Found = Some(Struct {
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
				match Is_Quote(&Mac.mac) {
					true => return,

					false => {},
				}

				self.MacroName = MacroName(&Mac.mac);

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
								self.Found = Some(Struct {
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
		match Count::Block_Shadows(&Block.stmts, self.Target) {
			true => {},

			false => visit::visit_block(self, Block),
		}
	}

	fn visit_expr_closure(&mut self, Node:&'ast syn::ExprClosure) {
		match Count::Closure_Shadows(Node, self.Target) {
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

		match Is_Quote(&Node.mac) {
			true => return,

			false => {},
		}

		self.MacroName = MacroName(&Node.mac);

		self.Search_Tokens(&Node.mac.tokens);
	}
}

impl<'a> Struct_Finder<'a> {

	/// Locate the target inside a macro token stream: a plain identifier
	/// token is replaced by the initialiser, and a `{Name}` format capture
	/// inside a string literal is renamed to a plain path or literal.
	fn Search_Tokens(&mut self, Tokens:&TokenStream) -> bool {
		let Trees:Vec<TokenTree> = Tokens.clone().into_iter().collect();

		for (Index, Tree) in Trees.iter().enumerate() {
			match Tree {
				TokenTree::Ident(Identifier) => {
					match Identifier == self.Target {
						true => {
							self.Found = Some(Struct {
								Borrow:Borrowed(&Trees, Index),

								Literal:false,

								Macro:true,

								MacroPath:self.MacroName.clone(),

								Shorthand:false,

								Span:Identifier.span(),

								Wrap:Paren::Need(self.Initializer),
							});

							return true;
						},

						false => {},
					}
				},

				TokenTree::Group(Group) => {
					match self.Search_Tokens(&Group.stream()) {
						true => return true,

						false => {},
					}
				},

				TokenTree::Literal(Literal) => {
					match Live::Captures(&Literal.to_string(), self.Target) {
						true => {
							// A `{Name}` format capture accepts only a bare
							// identifier: a literal would be read as a
							// positional argument index and a multi-segment
							// path as an unknown named argument.
							let Simple = match self.Initializer {
								Expr::Path(Path) => {
									Path.path.get_ident().is_some()
								},

								_ => false,
							};

							match Simple {
								true => {
									self.Found = Some(Struct {
										Borrow:false,

										Literal:true,

										Macro:true,

										MacroPath:self.MacroName.clone(),

										Shorthand:false,

										Span:Literal.span(),

										Wrap:false,
									});

									return true;
								},

								false => {},
							}
						},

						false => {},
					}
				},

				_ => {},
			}
		}

		false
	}
}

/// Whether the identifier at `Index` sits in a borrowing position of a macro
/// token stream: `&X`, `&mut X`, `*X`, `X.field`, `X.method()` or `X[index]`.
/// The AST visitor tracks these positions on parsed expressions; a macro's
/// tokens are flat, so the neighbouring tokens decide instead.
fn Borrowed(Trees:&[TokenTree], Index:usize) -> bool {

	let Before = match Index {
		0 => None,

		_ => Trees.get(Index - 1),
	};

	let After = Trees.get(Index + 1);

	let Receiver = matches!(After, Some(TokenTree::Punct(Punct)) if Punct.as_char() == '.');

	let Indexed = matches!(
		After,

		Some(TokenTree::Group(Group)) if Group.delimiter() == Delimiter::Bracket
	);

	(match Before {
		Some(TokenTree::Punct(Punct)) => {
			Punct.as_char() == '&' || Punct.as_char() == '*'
		},

		// `&mut X` is `&`, `mut`, `X`.
		Some(TokenTree::Ident(Identifier)) => {
			Identifier == "mut"
				&& matches!(
					match Index {
						0 => None,

						_ => Trees.get(Index - 2),
					},

					Some(TokenTree::Punct(Punct)) if Punct.as_char() == '&'
				)
		},

		_ => false,
	}) || Receiver
		|| Indexed
}

/// The last path segment of a macro's invocation path, e.g. `json` for
/// `serde_json::json!`.
fn MacroName(Mac:&syn::Macro) -> Option<String> {

	Mac.path.segments.last().map(|Each| Each.ident.to_string())
}

/// Whether the macro is `quote!`/`quote_spanned!`: its token stream is
/// interpolation (`#name`), not ordinary expression positions, so a binding
/// must never be spliced into it.
pub fn Is_Quote(Mac:&syn::Macro) -> bool {

	match Mac.path.segments.last() {
		Some(Each) => {
			let Name = Each.ident.to_string();

			Name == "quote" || Name == "quote_spanned"
		},

		None => false,
	}
}
