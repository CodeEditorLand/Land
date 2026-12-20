//! # Fact: derived facts as Rust realisations
//!
//! ## Contract
//!
//! - `Services!(<Path>)` MUST read the `Service` table from the store at
//!   `<Path>` and expand the service ids and `Known(<Id>) -> bool`.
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

use proc_macro::TokenStream;
use quote::quote;

#[macro_use]
mod Template;

use syn::LitStr;

/// Expand the derived service identifiers into Rust.
///
/// ```ignore
/// Fact::Services! { "../../Target/Knowledge.redb" }
/// ```
///
/// Expands to `pub const Services:&[&str]` and `pub fn Known(Id:&str) -> bool`.
#[proc_macro]
pub fn Services(Input:TokenStream) -> TokenStream {
	let Path:LitStr = F!(Take_Ok(
		syn::parse::<LitStr>(Input),
		Each,
		Why,
		return Why.to_compile_error().into()
	));

	let At = F!(Take_Ok(Locate(&Path.value()), Each, Why, {
		return syn::Error::new(Path.span(), Why).to_compile_error().into();
	}));

	let Snapshot = F!(Take_Ok(Store::Snapshot::Load(&At), Each, Why, {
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

	/// What is required of the Fact macros, each with the gate that decides
	/// it.
	const Spec:&[(&str, &str, &str, &str, &str)] = &[
		(
			"Services_Expand",
			"Substrate/Fact::Services",
			"Expands_From_Snapshot",
			"const Services + Known from the Service table",
			"cargo test -p Rest --test Fact",
		),
		(
			"Snapshot_Once",
			"Substrate/Fact",
			"Reads_One_Snapshot",
			"Store::Snapshot::Load, not per-table opens",
			"cargo test -p Store",
		),
	];

	fn Records() -> Vec<Store::Requirement::Type> {
		F!(
			Spec
				|> Mapped(|(Id, Subject, Predicate, Expected, Gate)| {
					Store::Requirement::Type {
						Element:String::from("Fact"),

						Id:Id.to_string(),

						Subject:Subject.to_string(),

						Predicate:Predicate.to_string(),

						Expected:Expected.to_string(),

						Gate:Gate.to_string(),

						Source:String::from("plan:Fact:Requirement"),

						Status:String::from("Declared"),
					}
				})
		)
	}

	#[test]
	fn the_facts_requirements_projection_is_current() {
		let CrateDir = Path::new(env!("CARGO_MANIFEST_DIR"));

		let Rows = Records();

		let Text = Store::Model::Requirement("Fact", "working-tree", &Rows);

		Projective::File::Write(CrateDir, "Requirement.md", &Text)
			.expect("writes");

		Projective::File::Gate(CrateDir, "Requirement.md", &Text)
			.expect("current");
	}
}
