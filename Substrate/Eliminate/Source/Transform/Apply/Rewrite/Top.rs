//! # Eliminate::Transform::Apply::Rewrite::Top: inline a private top-level const

/// Inline a private top-level `const` used once in the file, or report none.
pub(super) fn Fn(
	AST: &mut syn::File,

	Options: &Options::ContractOptionsRow,
) -> bool {
	for Index in 0..AST.items.len() {
		let syn::Item::Const(Const) = &AST.items[Index] else {
			continue;
		};

		match &Const.vis {
			syn::Visibility::Inherited => {},

			_ => continue,
		}

		match !Options.Body.InlineComments && !Const.attrs.is_empty() {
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

		match super::super::PreservePass::Occurrences::Fn(&Rendered, &Name) {
			1 => {},

			_ => continue,
		}

		match Safe::Fn::Fn(&Const.expr, Options.Body.MaxSize) {
			true => {},

			false => continue,
		}

		let Type = (*Const.ty).clone();

		let Init = (*Const.expr).clone();

		let mut Replacer = Replacer::RewriteReplacer {
			Name: Name.clone(),

			Replacement: {
				let Eliminated: syn::Expr = syn::parse_quote!({
					let Eliminated: #Type = #Init;

					Eliminated
				});

				Eliminated
			},

			Done: false,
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

use crate::{Contract::Options, Transform::Analyze::Safe};
use super::Replacer;
