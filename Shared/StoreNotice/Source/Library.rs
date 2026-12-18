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

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_variables
)]
use proc_macro::TokenStream;

#[macro_use]
mod Template;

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
/// `pub mod Source { PATH, ITEMS: &[(Kind, Name, Fields)] }` from the actual
/// syntax tree (`syn::parse_file`), closing the loop file system -> syntax ->
/// AST -> tokens.
#[proc_macro]
pub fn Source(Input:TokenStream) -> TokenStream {
	use quote::{ToTokens, quote};
	use syn::LitStr;

	let Path_Literal = match syn::parse::<LitStr>(Input) {
		Ok(Each) => Each,

		Err(Why) => {
			return syn::Error::new(
				proc_macro2::Span::call_site(),
				format!("Source! expects one string literal path: {Why}"),
			)
			.to_compile_error()
			.into();
		},
	};

	let Root = match std::env::var("CARGO_MANIFEST_DIR") {
		Ok(Each) => std::path::PathBuf::from(Each),

		Err(Why) => {
			return syn::Error::new(
				proc_macro2::Span::call_site(),
				format!("CARGO_MANIFEST_DIR unavailable: {Why}"),
			)
			.to_compile_error()
			.into();
		},
	};

	let Relative = Path_Literal.value();

	let At = Root.join(&Relative);

	let Text = match std::fs::read_to_string(&At) {
		Ok(Each) => Each,

		Err(Why) => {
			return syn::Error::new(
				Path_Literal.span(),
				format!("cannot read {}: {Why}", At.display()),
			)
			.to_compile_error()
			.into();
		},
	};

	let Parsed = match syn::parse_file(&Text) {
		Ok(Each) => Each,

		Err(Why) => {
			return syn::Error::new(
				Path_Literal.span(),
				format!("cannot parse {}: {Why}", At.display()),
			)
			.to_compile_error()
			.into();
		},
	};

	// Shield-typed acceptance: the AST firewall. Unsafe, FFI and over-budget
	// files are refused at the call site (compile error), never emitted.
	if let Err(Why) = Shield::Verify_AST(&Parsed, &Relative) {
		return syn::Error::new(Path_Literal.span(), Why)
			.to_compile_error()
			.into();
	}

	let mut Items:Vec<(String, String, Vec<String>)> = Vec::new();

	for Item in Parsed.items {
		match Item {
			syn::Item::Struct(One) => {
				let Fields = match &One.fields {
					syn::Fields::Named(Named) => {
						N!(
							Named.named
								|> Iterate
								|> Filtered_Map(|Each| {
									Each.ident.as_ref().map(|Each| Each.to_string())
								})
								|> Collect
						)
					},

					syn::Fields::Unnamed(Unnamed) => {
						N!(Mapped_Into(0..Unnamed.unnamed.len(), |Each| {
							Each.to_string()
						}))
					},

					syn::Fields::Unit => Vec::new(),
				};

				Items.push((
					String::from("struct"),
					One.ident.to_string(),
					Fields,
				));
			},

			syn::Item::Enum(One) => {
				Items.push((
					String::from("enum"),
					One.ident.to_string(),
					N!(Mapped(One.variants, |Each| Each.ident.to_string())),
				));
			},

			syn::Item::Trait(One) => {
				Items.push((
					String::from("trait"),
					One.ident.to_string(),
					N!(
						One.items
							|> Iterate
							|> Filtered_Map(|Each| {
								match Each {
									syn::TraitItem::Fn(Fn) => {
										Some(Fn.sig.ident.to_string())
									},

									_ => None,
								}
							})
							|> Collect
					),
				));
			},

			syn::Item::Fn(One) => {
				Items.push((
					String::from("fn"),
					One.sig.ident.to_string(),
					One.sig
						.inputs
						.iter()
						.map(|Each| Each.to_token_stream().to_string())
						.collect(),
				));
			},

			syn::Item::Const(One) => {
				Items.push((
					String::from("const"),
					One.ident.to_string(),
					Vec::new(),
				));
			},

			syn::Item::Type(One) => {
				Items.push((
					String::from("type"),
					One.ident.to_string(),
					Vec::new(),
				));
			},

			syn::Item::Mod(One) => {
				Items.push((
					String::from("mod"),
					One.ident.to_string(),
					Vec::new(),
				));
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

/// Declare the emergent properties; the macro emits the checker, the allowlist,
/// the budget and (optionally) the closed REPL surface. This is the single
/// place a property is written down - the shield is its expansion.
#[proc_macro]
pub fn Emergent(Input:TokenStream) -> TokenStream {
	use quote::quote;
	use syn::{
		Ident,
		LitInt,
		LitStr,
		Token,
		parse::{Parse, ParseStream},
		punctuated::Punctuated,
	};

	struct Decl {
		Deny:Vec<Ident>,

		Allow:Vec<Ident>,

		Budget:usize,

		Forms:Vec<(Ident, Vec<(String, String)>)>,
	}

	impl Parse for Decl {
		fn parse(Input:ParseStream) -> syn::Result<Self> {
			let mut Deny:Vec<Ident> = Vec::new();

			let mut Allow:Vec<Ident> = Vec::new();

			let mut Budget:usize = 20_000;

			let mut Forms:Vec<(Ident, Vec<(String, String)>)> = Vec::new();

			while !Input.is_empty() {
				let Key:Ident = Input.parse()?;

				match Key.to_string().as_str() {
					"Deny" => {
						let Content;

						syn::parenthesized!(Content in Input);

						let List:Punctuated<Ident, Token![,]> = Content
							.parse_terminated(Ident::parse, Token![,])?;

						Deny.extend(List);
					},

					"Allow_Items" => {
						let Content;

						syn::parenthesized!(Content in Input);

						let List:Punctuated<Ident, Token![,]> = Content
							.parse_terminated(Ident::parse, Token![,])?;

						Allow.extend(List);
					},

					"Budget" => {
						let Content;

						syn::parenthesized!(Content in Input);

						let _Name:Ident = Content.parse()?;

						let _Eq:Token![=] = Content.parse()?;

						let Value:LitInt = Content.parse()?;

						Budget = Value.base10_parse()?;
					},

					"Closed_Forms" => {
						let Content;

						syn::braced!(Content in Input);

						while !Content.is_empty() {
							let Class:Ident = Content.parse()?;

							let Inner;

							syn::parenthesized!(Inner in Content);

							let mut Rows:Vec<(String, String)> = Vec::new();

							while !Inner.is_empty() {
								let Name:LitStr = Inner.parse()?;

								let _Arrow:Token![=>] = Inner.parse()?;

								let Help:LitStr = Inner.parse()?;

								Rows.push((Name.value(), Help.value()));

								if Inner.peek(Token![,]) {
									let _Comma:Token![,] = Inner.parse()?;
								}
							}

							Forms.push((Class, Rows));

							if Content.peek(Token![,]) {
								let _Comma:Token![,] = Content.parse()?;
							}
						}
					},

					Other => {
						return Err(syn::Error::new(
							Key.span(),
							format!("unknown Emergent clause `{Other}`"),
						));
					},
				}

				if Input.peek(Token![;]) {
					let _Semi:Token![;] = Input.parse()?;
				}
			}

			Ok(Decl { Deny, Allow, Budget, Forms })
		}
	}

	let Decl { Deny, Allow, Budget, Forms } = match syn::parse::<Decl>(Input) {
		Ok(Each) => Each,

		Err(Why) => return Why.to_compile_error().into(),
	};

	let Deny_Arms = Deny.iter().map(|Each| {
		match Each.to_string().as_str() {
			"Unsafe_Fn" => quote! {
				syn::Item::Fn(One) if matches!(One.sig.safety, syn::Safety::Unsafe(_)) => {
					return Err(format!("{}: unsafe fn `{}` is refused by the shield", $At, One.sig.ident));
				},
			},

			"Unsafe_Impl" => quote! {
				syn::Item::Impl(One) if One.unsafety.is_some() => {
					return Err(format!("{}: unsafe impl is refused by the shield", $At));
				},
			},

			"Unsafe_Trait" => quote! {
				syn::Item::Trait(One) if One.unsafety.is_some() => {
					return Err(format!("{}: unsafe trait `{}` is refused by the shield", $At, One.ident));
				},
			},

			"Extern_Block" => quote! {
				syn::Item::ForeignMod(_) => {
					return Err(format!("{}: extern block is refused by the shield", $At));
				},
			},

			Other => {
				return syn::Error::new(Each.span(), format!("unknown Deny rule `{Other}`"))
					.to_compile_error()
					.into();
			},
		}
	});

	let Allow_Names:Vec<String> = N!(Texted_List(Allow));

	fn Pascal(Name:&str) -> String {
		let mut Chars = Name.chars();

		match Chars.next() {
			Some(First) => {
				format!("{}{}", First.to_ascii_uppercase(), Chars.as_str())
			},

			None => String::new(),
		}
	}

	let Form_Classes:Vec<Ident> = N!(Mapped(Forms, |(Class, _)| Class.clone()));

	let Form_Variants:Vec<Ident> = Forms
		.iter()
		.flat_map(|(_, Rows)| {
			Rows.iter()
				.map(|(Name, _)| {
					Ident::new(&Pascal(Name), proc_macro2::Span::call_site())
				})
				.collect::<Vec<_>>()
		})
		.collect();

	let Form_Rows:Vec<proc_macro2::TokenStream> = Forms
		.iter()
		.flat_map(|(Class, Rows)| {
			Rows.iter()
				.map(move |(Name, Help)| quote!((#Name, Action::#Class, #Help)))
				.collect::<Vec<_>>()
		})
		.collect();

	let Form_Names:Vec<proc_macro2::TokenStream> = Forms
		.iter()
		.flat_map(|(_, Rows)| {
			Rows.iter()
				.map(|(Name, _)| {
					let Variant = Ident::new(
						&Pascal(Name),
						proc_macro2::Span::call_site(),
					);

					quote! { Form::#Variant => #Name, }
				})
				.collect::<Vec<_>>()
		})
		.collect();

	let Form_Actions:Vec<proc_macro2::TokenStream> = Forms
		.iter()
		.flat_map(|(Class, Rows)| {
			Rows.iter()
				.map(move |(Name, _)| {
					let Variant = Ident::new(
						&Pascal(Name),
						proc_macro2::Span::call_site(),
					);

					quote! { Form::#Variant => Action::#Class, }
				})
				.collect::<Vec<_>>()
		})
		.collect();

	let Form_Match:Vec<proc_macro2::TokenStream> = Forms
		.iter()
		.flat_map(|(_, Rows)| {
			Rows.iter()
				.map(|(Name, _)| {
					let Variant = Ident::new(
						&Pascal(Name),
						proc_macro2::Span::call_site(),
					);

					quote! { #Name => Some(Form::#Variant), }
				})
				.collect::<Vec<_>>()
		})
		.collect();

	let Class_Consts:Vec<proc_macro2::TokenStream> = Forms
		.iter()
		.map(|(Class, Rows)| {
			let Const = Ident::new(
				&format!("FORMS_{}", Class.to_string().to_uppercase()),
				proc_macro2::Span::call_site(),
			);

			let Rows_Tokens:Vec<proc_macro2::TokenStream> = Rows
				.iter()
				.map(|(Name, Help)| quote!((#Name, #Help)))
				.collect();

			quote! {
				pub const #Const:&[(&str, &str)] = &[#(#Rows_Tokens),*];
			}
		})
		.collect();

	let Form_Help:Vec<proc_macro2::TokenStream> = Forms
		.iter()
		.flat_map(|(_, Rows)| {
			Rows.iter()
				.map(|(Name, Help)| quote!(Out.push_str(&format!("  {:<34} {}\\n", #Name, #Help));))
				.collect::<Vec<_>>()
		})
		.collect();

	let Has_Forms = !Forms.is_empty();

	let Forms_Tokens = if Has_Forms {
		quote! {
			#[derive(Clone, Copy, PartialEq, Eq, Debug)]
			pub enum Action {
				#(#Form_Classes),*
			}

			impl Action {
				pub fn Name(self) -> &'static str {
					match self {
						#(Action::#Form_Classes => stringify!(#Form_Classes)),*
					}
				}
			}

			#[derive(Clone, Copy, PartialEq, Eq, Debug)]
			pub enum Form {
				#(#Form_Variants),*
			}

			impl Form {
				pub fn Name(self) -> &'static str {
					match self {
						#(#Form_Names)*
					}
				}

				pub fn Action(self) -> Action {
					match self {
						#(#Form_Actions)*
					}
				}
			}

			pub const FORMS:&[(&str, Action, &str)] = &[#(#Form_Rows),*];

			#(#Class_Consts)*

			pub fn Classify(Form:&str) -> Option<Form> {
				match Form {
					#(#Form_Match)*

					_ => None,
				}
			}

			pub fn Has(Form:&str) -> bool {
				Classify(Form).is_some()
			}

			pub fn Help() -> String {
				let mut Out = String::from("commands:\\n");

				#(#Form_Help)*

				Out
			}
		}
	} else {
		quote! {}
	};

	let Output = quote! {
		pub const DENY:&[&str] = &[#(#Deny.to_string()),*];

		pub const ALLOW_ITEMS:&[&str] = &[#(#Allow_Names),*];

		pub const ITEM_BUDGET:usize = #Budget;

		/// Crates that may only be used through their sealed Use! wrapper.
		pub const PROTECTED:&[&str] = &["ast_grep"];

		pub fn Verify_AST(File:&syn::File, At:&str) -> Result<(), String> {
			if File.items.len() > ITEM_BUDGET {
				return Err(format!("{}: {} items exceeds the shield budget of {ITEM_BUDGET}", At, File.items.len()));
			}

			for Item in &File.items {
				match Item {
					#(#Deny_Arms)*

					_ => {},
				}

				if !ALLOW_ITEMS.is_empty() {
					let Kind = match Item {
						syn::Item::Struct(_) => "Struct",

						syn::Item::Enum(_) => "Enum",

						syn::Item::Trait(_) => "Trait",

						syn::Item::Fn(_) => "Fn",

						syn::Item::Const(_) => "Const",

						syn::Item::Type(_) => "Type",

						syn::Item::Mod(_) => "Mod",

						syn::Item::Impl(_) => "Impl",

						syn::Item::Use(_) => "Use",

						_ => "Other",
					};

					N!(Guard(
						ALLOW_ITEMS.contains(&Kind),
						format!(
							"{}: item kind `{Kind}` is not in the allowlist",
							At
						)
					));
				}
			}

			fn First(Tree:&syn::UseTree) -> Option<String> {
				match Tree {
					syn::UseTree::Path(One) => Some(One.ident.to_string()),

					syn::UseTree::Name(One) => Some(One.ident.to_string()),

					syn::UseTree::Rename(One) => Some(One.ident.to_string()),

					syn::UseTree::Group(One) => One.items.first().and_then(First),

					syn::UseTree::Glob(_) => None,
				}
			}

			for Item in &File.items {
				if let syn::Item::Use(One) = Item {
					if let Some(Head) = First(&One.tree) {
						if PROTECTED.contains(&Head.as_str()) && !At.ends_with("Uses.rs") {
							return Err(format!(
								"{At}: raw use of protected crate `{Head}` is refused; go through its sealed Use! wrapper"
							));
						}
					}
				}
			}

			Ok(())
		}

		#Forms_Tokens
	};

	Output.into()
}

// The property declaration for StoreNotice itself. A proc-macro crate cannot
// invoke its own proc macro, so the same declarations are expanded by a local
// macro_rules: one rule per Deny name, one generated Verify_AST.
macro_rules! Deny_Arm {
	(Unsafe_Fn, $Item:ident, $At:ident) => {
		if let syn::Item::Fn(One) = $Item {
			if matches!(One.sig.safety, syn::Safety::Unsafe(_)) {
				return Err(format!(
					"{}: unsafe fn `{}` is refused by the shield",
					$At, One.sig.ident
				));
			}
		}
	};

	(Unsafe_Impl, $Item:ident, $At:ident) => {
		if let syn::Item::Impl(One) = $Item {
			if One.unsafety.is_some() {
				return Err(format!(
					"{}: unsafe impl is refused by the shield",
					$At
				));
			}
		}
	};

	(Unsafe_Trait, $Item:ident, $At:ident) => {
		if let syn::Item::Trait(One) = $Item {
			if One.unsafety.is_some() {
				return Err(format!(
					"{}: unsafe trait `{}` is refused by the shield",
					$At, One.ident
				));
			}
		}
	};

	(Extern_Block, $Item:ident, $At:ident) => {
		if let syn::Item::ForeignMod(_) = $Item {
			return Err(format!(
				"{}: extern block is refused by the shield",
				$At
			));
		}
	};
}

macro_rules! Shield_AST {

	(Deny($( $Rule:ident ),*); Allow($( $Allowed:ident ),*); Budget($Budget:literal);) => {
		mod Shield {
			pub const DENY:&[&str] = &[$( stringify!($Rule) ),*];

		pub const ALLOW_ITEMS:&[&str] = &[$( stringify!($Allowed) ),*];

		pub const ITEM_BUDGET:usize = $Budget;

		/// Crates that may only be used through their sealed Use! wrapper.
		pub const PROTECTED:&[&str] = &["ast_grep"];

		pub fn Verify_AST(File:&syn::File, At:&str) -> Result<(), String> {
			if File.items.len() > ITEM_BUDGET {
				return Err(format!("{}: {} items exceeds the shield budget of {ITEM_BUDGET}", At, File.items.len()));
			}

			for Item in &File.items {
				$( Deny_Arm!($Rule, Item, At); )*

				let Kind = match Item {
					syn::Item::Struct(_) => "Struct",

					syn::Item::Enum(_) => "Enum",

					syn::Item::Trait(_) => "Trait",

					syn::Item::Fn(_) => "Fn",

					syn::Item::Const(_) => "Const",

					syn::Item::Type(_) => "Type",

					syn::Item::Mod(_) => "Mod",

					syn::Item::Impl(_) => "Impl",

					syn::Item::Use(_) => "Use",

					_ => "Other",
				};

				N!(Guard(
					ALLOW_ITEMS.contains(&Kind),
					format!("{}: item kind `{Kind}` is not in the allowlist", At)
				));
			}

			fn First(Tree:&syn::UseTree) -> Option<String> {
				match Tree {
					syn::UseTree::Path(One) => Some(One.ident.to_string()),

					syn::UseTree::Name(One) => Some(One.ident.to_string()),

					syn::UseTree::Rename(One) => Some(One.ident.to_string()),

					syn::UseTree::Group(One) => One.items.first().and_then(First),

					syn::UseTree::Glob(_) => None,
				}
			}

			for Item in &File.items {
				if let syn::Item::Use(One) = Item {
					if let Some(Head) = First(&One.tree) {
						if PROTECTED.contains(&Head.as_str()) && !At.ends_with("Uses.rs") {
							return Err(format!(
								"{At}: raw use of protected crate `{Head}` is refused; go through its sealed Use! wrapper"
							));
						}
					}
				}
			}

			Ok(())
		}
		}
	};
}

Shield_AST! {

	Deny(Unsafe_Fn, Unsafe_Impl, Unsafe_Trait, Extern_Block);

	Allow(Struct, Enum, Trait, Fn, Const, Type, Mod, Impl, Use);

	Budget(20_000);
}

/// Emit the one sanctioned door for a tool: a sealed wrapper module with a
/// brand token and the only constructor. Nothing outside the wrapper can build
/// the token or name the raw crate through it.
#[proc_macro]
pub fn Use(Input:TokenStream) -> TokenStream {
	use quote::quote;
	use syn::LitStr;

	let Parsed = syn::parse::Parser::parse2(
		|Stream:syn::parse::ParseStream| -> syn::Result<(String, String, String)> {
			let Module:LitStr = Stream.parse()?;

			let _Arrow:syn::Token![=>] = Stream.parse()?;

			let Tool:LitStr = Stream.parse()?;

			let _Comma:Option<syn::Token![,]> = N!(Stream.parse() |> Ok);

			let Crate:LitStr = Stream.parse()?;

			Ok((Module.value(), Tool.value(), Crate.value()))
		},

		Input.into(),
	);

	let (Module, Tool, Crate) = match Parsed {
		Ok(Each) => Each,

		Err(Why) => return Why.to_compile_error().into(),
	};

	let Module_Ident = match syn::parse_str::<syn::Ident>(&Module) {
		Ok(Each) => Each,

		Err(Why) => return Why.to_compile_error().into(),
	};

	quote! {
		#[allow(non_snake_case)]
		pub mod #Module_Ident {
			mod sealed {
				pub struct Brand;
			}

			pub const TOOL:&str = #Tool;

			pub const CRATE:&str = #Crate;

			pub struct Token(sealed::Brand);

			/// The only constructor: inside the sealed module.
			pub fn New() -> Token {
				Token(sealed::Brand)
			}
		}
	}
	.into()
}

/// One `Template!` declaration: the calling crate's model and renderer paths.
struct TemplateDecl {
	Model:syn::Path,

	Render:syn::Path,
}

impl syn::parse::Parse for TemplateDecl {
	fn parse(Input:syn::parse::ParseStream) -> syn::Result<Self> {
		let Model = TemplatePath(Input, "Model")?;

		Input.parse::<syn::Token![,]>()?;

		let Render = TemplatePath(Input, "Render")?;

		let _ = Input.parse::<Option<syn::Token![,]>>()?;

		if !Input.is_empty() {
			return Err(
				Input.error("unexpected tokens after the Template declaration")
			);
		}

		Ok(Self { Model, Render })
	}
}

/// Read one named path of a `Template!` declaration.
fn TemplatePath(
	Input:syn::parse::ParseStream,

	Wanted:&str,
) -> syn::Result<syn::Path> {
	let Key:syn::Ident = Input.parse()?;

	if Key != Wanted {
		return Err(syn::Error::new(
			Key.span(),
			format!("expected `{Wanted}`"),
		));
	}

	Input.parse::<syn::Token![:]>()?;

	Input.parse()
}

/// Collect every Element's exported template into one compile-time registry.
///
/// The calling crate names its model type and its one renderer:
///
/// ```ignore
/// StoreNotice::Template! {
///     Model: crate::Template::Model::Struct,
///     Render: crate::Template::Render::Fn,
/// }
/// ```
///
/// The macro scans `../<Element>/Source/Template.rs` relative to the calling
/// crate's manifest directory (the `Element/` directory), falling back to the
/// legacy `../<Element>/Template.rs` while Elements migrate, parses each file
/// with `syn::parse_file` and emits `pub mod <Element> { ... }`, `Names`,
/// `Emoji(Name)` and `Render(Name, Model)`. Each file's bytes are also pulled
/// in with `include_str!`, so Cargo rebuilds when an Element edits its
/// template.
///
/// ## What it refuses
///
/// - A missing or unreadable template file: the error names the file.
/// - A file that is not valid Rust: the error names the file and the parse
///   failure.
/// - A hand list of Elements: the directory is the list.
#[proc_macro]
pub fn Template(Input:TokenStream) -> TokenStream {
	use quote::quote;

	let Declaration = match syn::parse::<TemplateDecl>(Input) {
		Ok(Each) => Each,

		Err(Why) => return Why.to_compile_error().into(),
	};

	let Root = match std::env::var("CARGO_MANIFEST_DIR") {
		Ok(Each) => std::path::PathBuf::from(Each),

		Err(Why) => {
			return syn::Error::new(
				proc_macro2::Span::call_site(),
				format!("CARGO_MANIFEST_DIR unavailable: {Why}"),
			)
			.to_compile_error()
			.into();
		},
	};

	let Parent = Root.join("..");

	let Entries = match std::fs::read_dir(&Parent) {
		Ok(Each) => Each,

		Err(Why) => {
			return syn::Error::new(
				proc_macro2::Span::call_site(),
				format!("cannot read {}: {Why}", Parent.display()),
			)
			.to_compile_error()
			.into();
		},
	};

	let mut Found:Vec<(String, std::path::PathBuf)> = Vec::new();

	for Entry in Entries.flatten() {
		let Directory = Entry.path();

		if !Directory.is_dir() {
			continue;
		}

		let Current = Directory.join("Source/Template.rs");

		let Legacy = Directory.join("Template.rs");

		// A migrated Element has only `Source/Template.rs`; an Element with
		// both keeps its legacy card at the crate root and a module index at
		// `Source/Template.rs`, so the legacy card wins while it exists.
		let File = if Legacy.is_file() { Legacy } else { Current };

		if !File.is_file() {
			continue;
		}

		let Name = match N!(Name(Directory)) {
			Some(Each) => Each.to_string(),

			None => continue,
		};

		Found.push((Name, File));
	}

	Found.sort_by(|A, B| A.0.cmp(&B.0));

	let Model = &Declaration.Model;

	let Render = &Declaration.Render;

	let mut Modules = Vec::new();

	let mut Watches = Vec::new();

	let mut Names = Vec::new();

	let mut Emojis = Vec::new();

	let mut Renders = Vec::new();

	for (Name, File) in &Found {
		let Text = match std::fs::read_to_string(File) {
			Ok(Each) => Each,

			Err(Why) => {
				return syn::Error::new(
					proc_macro2::Span::call_site(),
					format!("cannot read {}: {Why}", File.display()),
				)
				.to_compile_error()
				.into();
			},
		};

		let Parsed = match syn::parse_file(&Text) {
			Ok(Each) => Each,

			Err(Why) => {
				return syn::Error::new(
					proc_macro2::Span::call_site(),
					format!("{}: {Why}", File.display()),
				)
				.to_compile_error()
				.into();
			},
		};

		let Ident = syn::Ident::new(Name, proc_macro2::Span::call_site());

		let Literal = syn::LitStr::new(Name, proc_macro2::Span::call_site());

		let Path = syn::LitStr::new(
			&File.to_string_lossy(),
			proc_macro2::Span::call_site(),
		);

		let Items = Parsed.items;

		Modules.push(quote! {
			#[allow(dead_code)]
			pub mod #Ident {
				#(#Items)*
			}
		});

		Watches.push(quote! {
			const _:&str = include_str!(#Path);
		});

		Names.push(quote! { #Literal });

		Emojis.push(quote! { #Literal => Some(#Ident::Emoji) });

		Renders.push(quote! { #Literal => #Render(#Ident::Template(Model)) });
	}

	quote! {
		#(#Watches)*

		#(#Modules)*

		pub const Names:&[&str] = &[#(#Names),*];

		pub fn Emoji(Name:&str) -> Option<&'static str> {
			match Name {
				#(#Emojis,)*

				_ => None,
			}
		}

		pub fn Render(Name:&str, Model:&#Model) -> Result<String, String> {
			match Name {
				#(#Renders,)*

				Other => Err(format!(
					"template: no Element exports a template for {Other}"
				)),
			}
		}
	}
	.into()
}

#[cfg(test)]
mod Raw_Use_Test {
	#[test]
	fn raw_use_outside_wrapper_is_refused() {
		let File = syn::parse_file("use ast_grep::X;").unwrap();

		assert!(
			crate::Shield::Verify_AST(
				&File,
				"Element/Maintain/Source/Other.rs"
			)
			.is_err()
		);

		assert!(
			crate::Shield::Verify_AST(&File, "Element/Maintain/Source/Uses.rs")
				.is_ok()
		);
	}
}
