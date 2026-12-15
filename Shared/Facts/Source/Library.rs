//! # Facts: derived facts as Rust realisations
//!
//! ## What this is
//!
//! Proc macros that read a derived fact file and expand it into Rust items. The first
//! one is `Services!`: it reads `Facts/Services.json` (produced by Rest from VSCode's
//! source through OXC) and expands to the service id list and a `Known` predicate.
//!
//! ## Why it exists
//!
//! A consumer that hand-writes VSCode's service ids, routes or method tables keeps a
//! second declaration of something the source already states. The derivation lives in
//! Rest; the macro turns it into Rust at the consumer, so the consumer's code is a
//! declaration of *which* fact it uses, not a copy of the fact.
//!
//! ## What it refuses
//!
//! - A missing or unreadable fact file: reported at the call site, never expanded to
//!   an empty list (an empty list would silently satisfy nothing).
//! - A fact file without a `Services` array: reported by name.
//! - A path that is not a string literal: the parser error names the expected shape.

use proc_macro::TokenStream;
use quote::quote;
use syn::LitStr;

/// Expand the derived service identifiers into Rust.
///
/// ```ignore
/// Facts::Services! { "../../Rest/Target/Store/Facts/Services.json" }
/// ```
///
/// Expands to `pub const Services:&[&str]` and `pub fn Known(Id:&str) -> bool`.
#[proc_macro]
pub fn Services(Input:TokenStream) -> TokenStream {
	let Path:LitStr = match syn::parse::<LitStr>(Input) {
		Ok(Each) => Each,

		Err(Why) => return Why.to_compile_error().into(),
	};

	let Text = match Read(&Path.value()) {
		Ok(Each) => Each,

		Err(Why) => {
			return syn::Error::new(Path.span(), Why)
				.to_compile_error()
				.into()
		}
	};

	let Value:serde_json::Value = match serde_json::from_str(&Text) {
		Ok(Each) => Each,

		Err(Why) => {
			return syn::Error::new(Path.span(), format!("fact file does not parse: {Why}"))
				.to_compile_error()
				.into()
		}
	};

	let Services = match Value.get("Services").and_then(|Each| Each.as_array()) {
		Some(Each) => Each,

		None => {
			return syn::Error::new(Path.span(), "fact file has no `Services` array")
				.to_compile_error()
				.into()
		}
	};

	let Ids:Vec<String> = Services
		.iter()
		.filter_map(|Each| Each.get("Id").and_then(|Id| Id.as_str()).map(String::from))
		.collect();

	if Ids.is_empty() {
		return syn::Error::new(Path.span(), "fact file declares no service identifiers")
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

/// Expand a generated Notice request into Rust.
///
/// ```ignore
/// Facts::Notice! { "../../Target/Store/Notice/Mountain.json" }
/// ```
///
/// The request is a static JSON file produced by a derivation (`Element` and `Needs`
/// as `[[From, Kind, Variant?], ...]`). The crate names the file; it does not restate
/// the request by hand.
#[proc_macro]
pub fn Notice(Input:TokenStream) -> TokenStream {
	let Path:LitStr = match syn::parse::<LitStr>(Input) {
		Ok(Each) => Each,

		Err(Why) => return Why.to_compile_error().into(),
	};

	let Text = match Read(&Path.value()) {
		Ok(Each) => Each,

		Err(Why) => {
			return syn::Error::new(Path.span(), Why)
				.to_compile_error()
				.into()
		}
	};

	let Value:serde_json::Value = match serde_json::from_str(&Text) {
		Ok(Each) => Each,

		Err(Why) => {
			return syn::Error::new(Path.span(), format!("request file does not parse: {Why}"))
				.to_compile_error()
				.into()
		}
	};

	let Element = match Value.get("Element").and_then(|Each| Each.as_str()) {
		Some(Each) => Each.to_string(),

		None => {
			return syn::Error::new(Path.span(), "request file has no `Element`")
				.to_compile_error()
				.into()
		}
	};

	let Rows:Vec<(String, String, String)> = match Value.get("Needs").and_then(|Each| Each.as_array())
	{
		Some(Each) => Each
			.iter()
			.map(|One| {
				let Parts = One.as_array();

				let At = |Index:usize| -> String {
					Parts
						.and_then(|Each| Each.get(Index))
						.and_then(|Each| Each.as_str())
						.unwrap_or_default()
						.to_string()
				};

				(At(0), At(1), At(2))
			})
			.collect(),

		None => {
			return syn::Error::new(Path.span(), "request file has no `Needs` array")
				.to_compile_error()
				.into()
		}
	};

	let Needs:Vec<Store::Poll::Need<'_>> = Rows
		.iter()
		.map(|(From, Kind, Variant)| Store::Poll::Need {
			From:From.as_str(),

			Kind:Kind.as_str(),

			Variant:Variant.as_str(),
		})
		.collect();

	match Store::Derive::Tokens(&Element, &Needs) {
		Ok(Tokens) => Tokens.into(),

		Err(Why) => syn::Error::new(Path.span(), Why)
			.to_compile_error()
			.into(),
	}
}

/// Read a fact file, relative to the calling crate's manifest directory.
fn Read(Path:&str) -> Result<String, String> {
	let Root = std::env::var("CARGO_MANIFEST_DIR")
		.map_err(|Each| format!("CARGO_MANIFEST_DIR is not set: {Each}"))?;

	let At = std::path::Path::new(&Root).join(Path);

	std::fs::read_to_string(&At).map_err(|Each| format!("cannot read {}: {Each}", At.display()))
}
