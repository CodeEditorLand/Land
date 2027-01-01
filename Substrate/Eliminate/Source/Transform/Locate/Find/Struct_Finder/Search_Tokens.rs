//! # Eliminate::Transform::Locate::Find::Struct_Finder::Search_Tokens: search a macro token stream

impl<'a> FindStruct_Finder<'a> {
	/// Locate the target inside a macro token stream: a plain identifier
	/// token is replaced by the initialiser, and a `{Name}` format capture
	/// inside a string literal is renamed to a plain path or literal.
	pub(super) fn Search_Tokens(&mut self, Tokens: &TokenStream) -> bool {
		let mut Prefix = false;

		self.Search_Tokens_With(Tokens, &mut Prefix)
	}

	/// Search `Tokens`, recording in `Prefix` whether any value-bearing token
	/// was seen before the read.
	fn Search_Tokens_With(
		&mut self,

		Tokens: &TokenStream,

		Prefix: &mut bool,
	) -> bool {
		let Trees: Vec<TokenTree> = Tokens.clone().into_iter().collect();

		for (Index, Tree) in Trees.iter().enumerate() {
			match Tree {
				TokenTree::Ident(Identifier) => {
					match Identifier == self.Target {
						true => {
							self.Found = Some(Located {
								Borrow: Borrowed::Fn(&Trees, Index),

								Literal: false,

								Macro: true,

								MacroPrefix: *Prefix,

								MacroPath: self.MacroName.clone(),

								Operand: true,

								Shorthand: false,

								Span: Identifier.span(),

								Wrap: Paren::Need(self.Initializer),
							});

							return true;
						},

						false => *Prefix = true,
					}
				},

				TokenTree::Group(Group) => {
					match self.Search_Tokens_With(&Group.stream(), Prefix) {
						true => return true,

						false => {},
					}
				},

				TokenTree::Literal(Literal) => {
					match Live::Captures::Fn(&Literal.to_string(), self.Target)
					{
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
									self.Found = Some(Located {
										Borrow: false,

										Literal: true,

										Macro: true,

										MacroPrefix: *Prefix,

										MacroPath: self.MacroName.clone(),

										Operand: false,

										Shorthand: false,

										Span: Literal.span(),

										Wrap: false,
									});

									return true;
								},

								false => {},
							}
						},

						false => {
							match HasNamedCapture(&Literal.to_string()) {
								true => *Prefix = true,

								false => {},
							}
						},
					}
				},

				_ => {},
			}
		}

		false
	}
}

/// Whether a literal contains a named `{Name}` format capture.
fn HasNamedCapture(Literal: &str) -> bool {
	let Chars: Vec<char> = Literal.chars().collect();

	let mut Position = 0usize;

	while Position < Chars.len() {
		match Chars[Position] {
			'{' => {
				match Chars.get(Position + 1) {
					Some('{') => {
						Position += 2;

						continue;
					},

					Some(Next) => {
						match Next.is_alphabetic() || *Next == '_' {
							true => return true,

							false => {},
						}
					},

					None => {},
				}

				Position += 1;
			},

			_ => Position += 1,
		}
	}

	false
}

use proc_macro2::{TokenStream, TokenTree};
use syn::Expr;

use crate::Transform::{Analyze::Live, Decide::Paren};
use super::{super::LocateFind as Located, Borrowed, FindStruct_Finder};
