//! # Eliminate::Transform::Apply::PreservePass::Top: inline a private top-level const

/// Inline a private top-level `const` used once in the file, or report none.
///
/// The count is over identifier tokens in the whole source: a macro token
/// stream, a type position or a pattern mention counts too, so a const used
/// anywhere but a single expression path is refused.
pub(super) fn Fn(
	Working: &str,

	Options: &Options::ContractOptionsRow,

	AST: &syn::File,
) -> Option<String> {
	for Item in &AST.items {
		let syn::Item::Const(Const) = Item else {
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

		match Occurrences::Fn(Working, &Name) {
			1 => {},

			_ => continue,
		}

		match Safe::Fn::Fn(&Const.expr, Options.Body.MaxSize) {
			true => {},

			false => continue,
		}

		let Some((ItemStart, _)) = Span::Tokens::Fn(Const, Working) else {
			continue;
		};

		let Leading = super::Leading::Fn(Working, ItemStart);

		match Leading {
			Some(_) => {
				match Options.Body.InlineComments {
					true => {},

					false => continue,
				}
			},

			None => {},
		}

		let mut Locator = Locator::PreservePassLocator {
			Name: &Name,

			Init: &Const.expr,

			Found: None,
		};

		Locator.visit_file(AST);

		let Some(Found) = Locator.Found else { continue };

		match Splice::Fn(
			Working,
			Const,
			&Name,
			&Found,
			Leading,
			Options.Body.InlineComments,
		) {
			Some(Next) => return Some(Next),

			None => continue,
		}
	}

	None
}

use syn::visit::Visit;

use crate::{
	Contract::Options,
	Transform::{Analyze::Safe, Locate::Span},
};
use super::{super::PreservePass::Occurrences, Locator, Splice};
