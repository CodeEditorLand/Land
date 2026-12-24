//! # Eliminate::Transform::Apply::PreservePass::Top: inline a private top-level const

use syn::visit::Visit;

use crate::Contract::Options;

use crate::Transform::Analyze::Safe;
use crate::Transform::Locate::Span;

use super::Locator;
use super::Splice;

use super::super::PreservePass::Occurrences;

/// Inline a private top-level `const` used once in the file, or report none.
///
/// The count is over identifier tokens in the whole source: a macro token
/// stream, a type position or a pattern mention counts too, so a const used
/// anywhere but a single expression path is refused.
pub(super) fn Fn(
	Working:&str,

	Options:&Options::Struct,

	AST:&syn::File,
) -> Option<String> {
	for Item in &AST.items {
		let syn::Item::Const(Const) = Item else {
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

		match Occurrences::Fn(Working, &Name) {
			1 => {},

			_ => continue,
		}

		match Safe::Fn::Fn(&Const.expr, Options.MaxSize) {
			true => {},

			false => continue,
		}

		let Some((ItemStart, _)) = Span::Tokens::Fn(Const, Working) else {
			continue;
		};

		let Leading = super::Leading::Fn(Working, ItemStart);

		match Leading {
			Some(_) => {
				match Options.InlineComments {
					true => {},

					false => continue,
				}
			},

			None => {},
		}

		let mut Locator = Locator::Struct {
			Name:&Name, Init:&Const.expr, Found:None,
		};

		Locator.visit_file(AST);

		let Some(Found) = Locator.Found else { continue };

		match Splice::Fn(
			Working,
			Const,
			&Name,
			&Found,
			Leading,
			Options.InlineComments,
		) {
			Some(Next) => return Some(Next),

			None => continue,
		}
	}

	None
}
