//! # Eliminate::Transform::Apply::Rewrite::Substitutor::Substitute_Tokens: replace inside a macro

impl<'a> Struct<'a> {
	/// Replace the target inside a macro token stream: an identifier token
	/// becomes the initialiser, and a `{Name}` format capture inside a string
	/// literal is renamed when the initialiser is a plain path or literal.
	pub(super) fn Substitute_Tokens(&self, Tokens:&mut TokenStream) -> bool {
		let mut Out = TokenStream::new();

		let mut Replaced = false;

		for Tree in Tokens.clone() {
			match Tree.clone() {
				TokenTree::Ident(Identifier) => {
					match Identifier == self.Target {
						true => {
							(match self.Type {
								Some(Type) => Typed::Fn(self.Replacement, Type),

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

					match Live::Captures::Fn(&Text, self.Target) {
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

use proc_macro2::{Group, TokenStream, TokenTree};
use quote::ToTokens;
use syn::Expr;

use crate::Transform::Analyze::Live;
use crate::Transform::Decide::Paren;

use super::super::Typed;

use super::Struct;
