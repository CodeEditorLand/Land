//! # Eliminate::Transform::Locate::Find::Struct_Finder::Search_Tokens: search a macro token stream

use proc_macro2::{TokenStream, TokenTree};
use syn::Expr;

use crate::Transform::Analyze::Live;
use crate::Transform::Decide::Paren;

use super::super::Struct as Located;

use super::Borrowed;
use super::Struct;

impl<'a> Struct<'a> {
	/// Locate the target inside a macro token stream: a plain identifier
	/// token is replaced by the initialiser, and a `{Name}` format capture
	/// inside a string literal is renamed to a plain path or literal.
	pub(super) fn Search_Tokens(&mut self, Tokens:&TokenStream) -> bool {
		let Trees:Vec<TokenTree> = Tokens.clone().into_iter().collect();

		for (Index, Tree) in Trees.iter().enumerate() {
			match Tree {
				TokenTree::Ident(Identifier) => {
					match Identifier == self.Target {
						true => {
							self.Found = Some(Located {
								Borrow:Borrowed::Fn(&Trees, Index),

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
					match Live::Captures::Fn(&Literal.to_string(), self.Target) {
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
