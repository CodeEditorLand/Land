//! # StoreNotice: the `Notice!` proc macro
//!
//! ## What this is
//!
//! The macro form of an Element's Notice:
//!
//! ```ignore
//! StoreNotice::Notice! {
//!     Element: "Rest",
//!     Needs: [("Rest", "Tree", "Server"), ("Sky", "Pages")],
//! }
//! ```
//!
//! A need is `(producer, kind)` or `(producer, kind, variant)`; omitting the
//! variant means "any". The macro expands to `pub mod Notice` with `Element`,
//! `Needs` and `Poll(Store)`.
//!
//! ## Why it exists
//!
//! The expansion and the projection (`Store::Derive::Notice`) must be the same
//! shape. Both call one emitter, `Store::Derive::Tokens`, so there is no second
//! copy to drift: the macro splices the tokens, and the projection renders the
//! same tokens to text.
//!
//! The paths in the expansion name the `Store` crate directly
//! (`::Store::Poll`), so the calling crate needs `Store` as a dependency and
//! nothing else.
//!
//! ## What it refuses
//!
//! - A declaration that is not `Element: "..."` followed by `Needs: [...]`:
//!   refused by the parser with the expected shape.
//! - A need that is not a tuple of two or three string literals: refused by
//!   name.
//! - What `Store::Derive::Tokens` refuses - an empty element, an empty producer
//!   or kind, or an element name that cannot be a string literal: reported at
//!   the call site.

use proc_macro::TokenStream;
use syn::{
	Ident,
	LitStr,
	Token,
	bracketed,
	parenthesized,
	parse::{Parse, ParseStream},
};

/// One parsed `Notice!` declaration.
struct Declaration {
	Element:String,

	Needs:Vec<(String, String, String)>,
}

impl Parse for Declaration {
	fn parse(Input:ParseStream) -> syn::Result<Self> {
		let Name:Ident = Input.parse()?;

		if Name != "Element" {
			return Err(syn::Error::new(Name.span(), "expected `Element`"));
		}

		Input.parse::<Token![:]>()?;

		let Element:LitStr = Input.parse()?;

		Input.parse::<Token![,]>()?;

		let Name:Ident = Input.parse()?;

		if Name != "Needs" {
			return Err(syn::Error::new(Name.span(), "expected `Needs`"));
		}

		Input.parse::<Token![:]>()?;

		let Content;

		bracketed!(Content in Input);

		let mut Needs = Vec::new();

		while !Content.is_empty() {
			let Paren;

			parenthesized!(Paren in Content);

			let From:LitStr = Paren.parse()?;

			Paren.parse::<Token![,]>()?;

			let Kind:LitStr = Paren.parse()?;

			let Variant = if Paren.peek(Token![,]) {
				Paren.parse::<Token![,]>()?;

				if Paren.is_empty() {
					String::new()
				} else {
					Paren.parse::<LitStr>()?.value()
				}
			} else {
				String::new()
			};

			if !Paren.is_empty() {
				return Err(Paren.error(
					"a need is (producer, kind) or (producer, kind, variant)",
				));
			}

			Needs.push((From.value(), Kind.value(), Variant));

			if Content.peek(Token![,]) {
				Content.parse::<Token![,]>()?;
			}
		}

		let _ = Input.parse::<Option<Token![,]>>()?;

		if !Input.is_empty() {
			return Err(
				Input.error("unexpected tokens after the Notice declaration")
			);
		}

		Ok(Self { Element:Element.value(), Needs })
	}
}

/// Expand one Element's Notice.
#[proc_macro]
pub fn Notice(Input:TokenStream) -> TokenStream {
	let Declaration = match syn::parse::<Declaration>(Input) {
		Ok(Each) => Each,

		Err(Why) => return Why.to_compile_error().into(),
	};

	let Needs:Vec<Store::Poll::Need<'_>> = Declaration
		.Needs
		.iter()
		.map(|(From, Kind, Variant)| {
			Store::Poll::Need {
				From:From.as_str(),

				Kind:Kind.as_str(),

				Variant:Variant.as_str(),
			}
		})
		.collect();

	match Store::Derive::Tokens(&Declaration.Element, &Needs) {
		Ok(Tokens) => Tokens.into(),

		Err(Why) => {
			syn::Error::new(proc_macro2::Span::call_site(), Why)
				.to_compile_error()
				.into()
		},
	}
}

#[cfg(test)]
mod Requirements_Test {

	use std::path::Path;

	/// What is required of the Notice macro, each with the gate that decides
	/// it.
	const Specs:&[(&str, &str, &str, &str, &str)] = &[
		(
			"Splices_Emitter",
			"Shared/StoreNotice::Notice!",
			"Splices_Store_Derive_Tokens",
			"expansion is Store::Derive::Tokens, not a second emitter",
			"cargo test -p Rest --test Notice",
		),
		(
			"Needs_Syntax",
			"Shared/StoreNotice::Notice!",
			"Accepts_Need_Shapes",
			"(producer, kind) or (producer, kind, variant)",
			"cargo test -p Rest --test Notice",
		),
		(
			"Refuses_Invalid",
			"Shared/StoreNotice::Notice!",
			"Refuses_Empty_Names",
			"empty element/producer/kind refused at the call site",
			"Store::Derive::Tokens",
		),
	];

	fn Records() -> Vec<Store::Requirement::Type> {
		Specs
			.iter()
			.map(|(Id, Subject, Predicate, Expected, Gate)| {
				Store::Requirement::Type {
					Element:String::from("StoreNotice"),

					Id:Id.to_string(),

					Subject:Subject.to_string(),

					Predicate:Predicate.to_string(),

					Expected:Expected.to_string(),

					Gate:Gate.to_string(),

					Source:String::from("plan:StoreNotice:Requirements"),

					Status:String::from("Declared"),
				}
			})
			.collect()
	}

	#[test]
	fn the_store_notice_requirements_projection_is_current() {
		let CrateDir = Path::new(env!("CARGO_MANIFEST_DIR"));

		let Rows = Records();

		let Text =
			Store::Model::Requirements("StoreNotice", "working-tree", &Rows);

		Store::Model::Write(CrateDir, "Requirements.md", &Text)
			.expect("writes");

		Store::Model::Gate(CrateDir, "Requirements.md", &Text)
			.expect("current");
	}
}
