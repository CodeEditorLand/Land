//! # Facts: derived facts as Rust realisations
//!
//! ## What this is
//!
//! Proc macros that read the store and expand a fact into Rust items.
//! `Services!` reads the `Service` table (written by the discovery pass from
//! the pinned source) and expands the service id list and a `Known` predicate.
//!
//! ## Why it exists
//!
//! A consumer that hand-writes VSCode's service ids, routes or method tables
//! keeps a second declaration of something the source already states. The
//! derivation belongs to the discovery owner; the fact lives in redb; the
//! macro turns it into Rust at the consumer, so the consumer's code is a
//! declaration of *which* fact it uses, not a copy of the fact.
//!
//! ## What it refuses
//!
//! - An absent store: reported at the call site, never expanded to an empty
//!   list (an empty list would silently satisfy nothing).
//! - No services: reported by name.
//! - A path that is not a string literal: the parser error names the expected
//!   shape.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use proc_macro::TokenStream;
use quote::quote;

#[macro_use]
mod Template;

use syn::LitStr;

/// Expand the derived service identifiers into Rust.
///
/// ```ignore
/// Facts::Services! { "../../Target/Knowledge.redb" }
/// ```
///
/// Expands to `pub const Services:&[&str]` and `pub fn Known(Id:&str) -> bool`.
#[proc_macro]
pub fn Services(Input:TokenStream) -> TokenStream {
	let Path:LitStr =	F!(Take_Ok(syn::parse::<LitStr>(Input), Each, Why, return Why.to_compile_error().into()));

	let At =	F!(Take_Ok(Locate(&Path.value()), Each, Why, {
		return syn::Error::new(Path.span(), Why).to_compile_error().into();
	}));

	let Snapshot =	F!(Take_Ok(Store::Snapshot::Load(&At), Each, Why, {
		return syn::Error::new(Path.span(), Why).to_compile_error().into();
	}));

	let Ids:Vec<String> = F!(
		Snapshot.Services
			|> Iterate
			|> Map(|Each| Each.Id.clone())
			|> Collect
	);

	if Ids.is_empty() {
		return syn::Error::new(
			Path.span(),
			"the Service table declares no identifiers",
		)
		.to_compile_error()
		.into();
	}

	quote! {
		/// Every service identifier VSCode declares (`createDecorator('...')`).
		pub const Services:&[&str] = &[#(#Ids),*];

		/// True when the id is one VSCode declares.
		pub fn Known(Id:&str) -> bool {
			Services.contains(&Id)
		}
	}
	.into()
}

/// Resolve a store path relative to the calling crate's manifest directory.
fn Locate(Path:&str) -> Result<std::path::PathBuf, String> {
	let Root = F!(
		std::env::var("CARGO_MANIFEST_DIR")
			|> Context("CARGO_MANIFEST_DIR is not set")
	)?;

	Ok(std::path::Path::new(&Root).join(Path))
}

#[cfg(test)]
mod Requirements_Test {
	use std::path::Path;

	/// What is required of the Facts macros, each with the gate that decides
	/// it.
	const Specs:&[(&str, &str, &str, &str, &str)] = &[
		(
			"Services_Expand",
			"Shared/Facts::Services",
			"Expands_From_Snapshot",
			"const Services + Known from the Service table",
			"cargo test -p Rest --test Facts",
		),
		(
			"Snapshot_Once",
			"Shared/Facts",
			"Reads_One_Snapshot",
			"Store::Snapshot::Load, not per-table opens",
			"cargo test -p Store",
		),
	];

	fn Records() -> Vec<Store::Requirement::Type> {
		F!(
			Specs
				|> Mapped(|(Id, Subject, Predicate, Expected, Gate)| {
					Store::Requirement::Type {
						Element:String::from("Facts"),

						Id:Id.to_string(),

						Subject:Subject.to_string(),

						Predicate:Predicate.to_string(),

						Expected:Expected.to_string(),

						Gate:Gate.to_string(),

						Source:String::from("plan:Facts:Requirements"),

						Status:String::from("Declared"),
					}
				})
		)
	}

	#[test]
	fn the_facts_requirements_projection_is_current() {
		let CrateDir = Path::new(env!("CARGO_MANIFEST_DIR"));

		let Rows = Records();

		let Text = Store::Model::Requirements("Facts", "working-tree", &Rows);

		Store::Model::Write(CrateDir, "Requirements.md", &Text)
			.expect("writes");

		Store::Model::Gate(CrateDir, "Requirements.md", &Text)
			.expect("current");
	}
}
