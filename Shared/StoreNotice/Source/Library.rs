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


/// Parse one source file at compile time and emit its AST as typed constants.
///
/// The path is relative to the calling crate's manifest directory:
/// `StoreNotice::Source!("../../Shared/Store/Source/Eval.rs");` expands to
/// `pub mod Source { PATH, ITEMS: &[(Kind, Name, Fields)] }` from the actual syntax
/// tree (`syn::parse_file`), closing the loop file system -> syntax -> AST -> tokens.
#[proc_macro]
pub fn Source(Input:TokenStream) -> TokenStream {
	use quote::{quote, ToTokens};
	use syn::LitStr;

	let Path_Literal = match syn::parse::<LitStr>(Input) {
		Ok(Each) => Each,

		Err(Why) => {
			return syn::Error::new(proc_macro2::Span::call_site(), format!("Source! expects one string literal path: {Why}"))
				.to_compile_error()
				.into();
		},
	};

	let Root = match std::env::var("CARGO_MANIFEST_DIR") {
		Ok(Each) => std::path::PathBuf::from(Each),

		Err(Why) => {
			return syn::Error::new(proc_macro2::Span::call_site(), format!("CARGO_MANIFEST_DIR unavailable: {Why}"))
				.to_compile_error()
				.into();
		},
	};

	let Relative = Path_Literal.value();

	let At = Root.join(&Relative);

	let Text = match std::fs::read_to_string(&At) {
		Ok(Each) => Each,

		Err(Why) => {
			return syn::Error::new(Path_Literal.span(), format!("cannot read {}: {Why}", At.display()))
				.to_compile_error()
				.into();
		},
	};

	let Parsed = match syn::parse_file(&Text) {
		Ok(Each) => Each,

		Err(Why) => {
			return syn::Error::new(Path_Literal.span(), format!("cannot parse {}: {Why}", At.display()))
				.to_compile_error()
				.into();
		},
	};

	// Shield-typed acceptance: the AST firewall. Unsafe, FFI and over-budget
	// files are refused at the call site (compile error), never emitted.
	if let Err(Why) = Verify_Ast(&Parsed, &Relative) {
		return syn::Error::new(Path_Literal.span(), Why).to_compile_error().into();
	}

	let mut Items:Vec<(String, String, Vec<String>)> = Vec::new();

	for Item in Parsed.items {
		match Item {
			syn::Item::Struct(One) => {
				let Fields = match &One.fields {
					syn::Fields::Named(Named) => Named
						.named
						.iter()
						.filter_map(|Each| Each.ident.as_ref().map(|Each| Each.to_string()))
						.collect(),

					syn::Fields::Unnamed(Unnamed) => (0..Unnamed.unnamed.len()).map(|Each| Each.to_string()).collect(),

					syn::Fields::Unit => Vec::new(),
				};

				Items.push((String::from("struct"), One.ident.to_string(), Fields));
			},

			syn::Item::Enum(One) => {
				Items.push((
					String::from("enum"),
					One.ident.to_string(),
					One.variants.iter().map(|Each| Each.ident.to_string()).collect(),
				));
			},

			syn::Item::Trait(One) => {
				Items.push((
					String::from("trait"),
					One.ident.to_string(),
					One.items
						.iter()
						.filter_map(|Each| match Each {
							syn::TraitItem::Fn(Fn) => Some(Fn.sig.ident.to_string()),

							_ => None,
						})
						.collect(),
				));
			},

			syn::Item::Fn(One) => {
				Items.push((
					String::from("fn"),
					One.sig.ident.to_string(),
					One.sig.inputs.iter().map(|Each| Each.to_token_stream().to_string()).collect(),
				));
			},

			syn::Item::Const(One) => {
				Items.push((String::from("const"), One.ident.to_string(), Vec::new()));
			},

			syn::Item::Type(One) => {
				Items.push((String::from("type"), One.ident.to_string(), Vec::new()));
			},

			syn::Item::Mod(One) => {
				Items.push((String::from("mod"), One.ident.to_string(), Vec::new()));
			},

			_ => {},
		}
	}

	let Count = Items.len();

	let Entries = Items.iter().map(|(Kind, Name, Fields)| {
		let Fields = Fields.iter().map(|Each| quote!(#Each));

		quote!((#Kind, #Name, &[#(#Fields),*]))
	});

	quote! {
		pub mod Source {
			pub const PATH:&str = #Relative;

			pub const COUNT:usize = #Count;

			pub const ITEMS:&[(&str, &str, &[&str])] = &[#(#Entries),*];
		}
	}
	.into()
}


/// The AST acceptance predicate every Shield-typed proc macro shares: no `unsafe`
/// functions/impls/traits, no `extern` blocks, bounded item count. A refusal is a
/// compile error at the call site - the shield is the macro's acceptance, not a
/// runtime check.
fn Verify_Ast(File:&syn::File, At:&str) -> Result<(), String> {
	const BUDGET:usize = 20_000;

	if File.items.len() > BUDGET {
		return Err(format!("{At}: {} items exceeds the AST budget of {BUDGET}", File.items.len()));
	}

	for Item in &File.items {
		match Item {
			syn::Item::Fn(One) if One.sig.unsafety.is_some() => {
				return Err(format!("{At}: unsafe fn `{}` is refused by the AST shield", One.sig.ident));
			},

			syn::Item::Impl(One) if One.unsafety.is_some() => {
				return Err(format!("{At}: unsafe impl is refused by the AST shield"));
			},

			syn::Item::Trait(One) if One.unsafety.is_some() => {
				return Err(format!("{At}: unsafe trait `{}` is refused by the AST shield", One.ident));
			},

			syn::Item::ForeignMod(_) => {
				return Err(format!("{At}: extern block is refused by the AST shield"));
			},

			_ => {},
		}
	}

	Ok(())
}
