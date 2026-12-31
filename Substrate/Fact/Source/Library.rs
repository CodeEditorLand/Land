//! # Fact: derived facts as Rust realisations
//!
//! ## Contract
//!
//! - `Services!(<Path>)` MUST read the `Service` table from the store at
//!   `<Path>` and expand the folded service id projection (`Services` and
//!   `Known(<ID>) -> bool`) plus the canonical Container/Carrier rows:
//!   `ServiceBody`, `ServiceSubject` (via `Carrier::Define_Container_Kind!`)
//!   and `Service_Containers()` returning
//!   `Vec<Carrier::Container<ServiceSubject>>`; the consumer crate depends on
//!   `Carrier`.
//! - An absent store or absent services MUST be reported at the call site,
//!   never expanded to an empty list.
//! - A non-string-literal path MUST fail with a parser error naming the
//!   expected shape.
//!
//! ## Limits
//!
//! - Proc-macro face only; derivation belongs to the discovery owner and the
//!   fact lives in redb.
//! - No store mutation and no runtime lookup; the expansion is compile-time.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[macro_use]
mod Template;

mod Locate;

/// Expand the derived service identifiers and their canonical Container rows
/// into Rust.
///
/// ```ignore
/// Fact::Services! { "../../Target/Knowledge.redb" }
/// ```
///
/// Expands to `pub const Services:&[&str]`, `pub fn Known(ID:&str) -> bool`,
/// `pub struct ServiceBody`, the `ServiceSubject` Container Kind and
/// `pub fn Service_Containers() -> Vec<Carrier::Container<ServiceSubject>>`.
#[proc_macro]
pub fn Services(Input: TokenStream) -> TokenStream {
	let Path: LitStr = F!(Take_Ok(
		syn::parse::<LitStr>(Input),
		Each,
		Why,
		return Why.to_compile_error().into()
	));

	let At = F!(Take_Ok(Locate::Fn(&Path.value()), Each, Why, {
		return syn::Error::new(Path.span(), Why).to_compile_error().into();
	}));

	let Snapshot =
		F!(Take_Ok(Store::Foundation::Snapshot::Load::Fn(&At), Each, Why, {
			return syn::Error::new(Path.span(), Why).to_compile_error().into();
		}));

	let IDs: Vec<String> = F!(
		Snapshot.Services
			|> Iterate
			|> Map(|Each| Each.ID.clone())
			|> Collect
	);

	if IDs.is_empty() {
		return syn::Error::new(
			Path.span(),
			"the Service table declares no identifiers",
		)
		.to_compile_error()
		.into();
	}

	let Container_Rows: Vec<_> = Snapshot
		.Services
		.iter()
		.map(|Each| {
			let ID = &Each.ID;

			let Symbol = &Each.Symbol;

			let Module = &Each.Module;

			let Side = &Each.Side;

			let Derivation = &Each.Derivation;

			quote! {
				Carrier::Container::<ServiceSubject>::From_Body(
					String::from(#ID),

					ServiceBody {
						ID:String::from(#ID),

						Symbol:String::from(#Symbol),

						Module:String::from(#Module),

						Side:String::from(#Side),

						Derivation:String::from(#Derivation),
					},
				)
			}
		})
		.collect();

	quote! {
		/// Every service identifier VSCode declares (`createDecorator('...')`).
		pub const Services:&[&str] = &[#(#IDs),*];

		/// Typed body of one declared service Container row.
		#[derive(Debug, Clone, PartialEq, Eq)]
		pub struct ServiceBody {
			/// Service identifier (`createDecorator('...')`).
			pub ID:String,

			/// Declaring symbol.
			pub Symbol:String,

			/// Tree-relative declaring module.
			pub Module:String,

			/// Runtime side (`node`, `browser`, `both` or `unknown`).
			pub Side:String,

			/// Producing derivation.
			pub Derivation:String,
		}

		/// Container subject Kind of a declared service row.
		Carrier::Define_Container_Kind!(ServiceSubject, "Service", ServiceBody);

		/// Every declared service as one canonical Container row.
		pub fn Service_Containers() -> Vec<Carrier::Container<ServiceSubject>> {
			vec![#(#Container_Rows),*]
		}

		/// True when the id is one VSCode declares.
		pub fn Known(ID:&str) -> bool {
			Services.contains(&ID)
		}
	}
	.into()
}

use proc_macro::TokenStream;
use quote::quote;
use syn::LitStr;
