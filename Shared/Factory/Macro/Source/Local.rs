//! # Local: generic local-lexeme expansion
//!
//! ## What this is
//!
//! `Local!(V, Alias_Text(...))` reads the calling crate's `L! { local V ... }`
//! block, compiles it with `LexiconCore`, and expands the call through the same
//! `Table::Expand` engine as `T!`, stamping template tokens with the call-site
//! shape-name span.
//!
//! ## Why it exists
//!
//! One generic proc macro serves every local lexicon name; `L!` emits the
//! forwarding `macro_rules!` wrapper automatically.
//!
//! ## What it refuses
//!
//! - A call that is not `Name(Arg, ...)` or a pipe.
//! - A local lexicon file with no matching `local <Name>` block.
//! - Any unknown shape/atom, wrong arity or malformed pipe from LexiconCore.

use proc_macro::TokenStream;
use proc_macro2::{Literal as Pm_Literal, TokenStream as Stream};
use quote::quote;
use syn::{
	Ident as SynIdent, Token,
	parse::{Parse, ParseStream},
};

use LexiconCore::Piece::{From_Stream, To_Stream};

/// Expand one local lexeme call.
pub(crate) fn Fn(Input:TokenStream) -> TokenStream {
	let Stream = Stream::from(Input);

	match Expand(Stream) {
		Ok(Output) => Output.into(),

		Err(Why) => {
			let Literal = Pm_Literal::string(&Why);

			quote! { compile_error!(#Literal) }.into()
		},
	}
}

fn Expand(Stream:Stream) -> Result<Stream, String> {
	let Request:Request = syn::parse2(Stream).map_err(|Why| Why.to_string())?;

	let Table = Local_Table(&Request.Name.to_string())?;

	let Pieces = From_Stream(Request.Body);

	let Output = Table.Expand(&Pieces)?;

	Ok(To_Stream(&Output))
}

struct Request {
	Name:SynIdent,

	Body:Stream,
}

impl Parse for Request {
	fn parse(Input:ParseStream) -> syn::Result<Self> {
		let Name:SynIdent = Input.parse()?;

		Input.parse::<Token![,]>()?;

		let Body:Stream = Input.parse()?;

		Ok(Self { Name, Body })
	}
}

fn Local_Table(Name:&str) -> Result<LexiconCore::Table::Table, String> {
	let Root = std::env::var("CARGO_MANIFEST_DIR")
		.map_err(|Why| format!("FactoryMacro::Local! needs CARGO_MANIFEST_DIR: {Why}"))?;

	let Candidates = [
		"Configuration/Source/Template.rs",
		"Source/Template.rs",
		"Configuration/Source/Lexeme.rs",
		"Source/Lexeme.rs",
	];

	let mut Seen:Vec<String> = Vec::new();

	for Relative in Candidates {
		let At = std::path::Path::new(&Root).join(Relative);

		if !At.is_file() {
			continue;
		}

		Seen.push(Relative.to_string());

		let Source = std::fs::read_to_string(&At)
			.map_err(|Why| format!("{}: {Why}", At.display()))?;

		let Tables = LexiconCore::Compile::All(&Source)
			.map_err(|Why| format!("{}: {Why}", At.display()))?;

		for Table in Tables {
			let Matches = match Table.Name.as_deref() {
				Some(Each) => Each == Name,

				None => Name == "T",
			};

			if Table.Local && Matches {
				return Ok(Table);
			}
		}
	}

	Err(format!(
		"FactoryMacro::Local! found no local `L! {{ local {Name} ... }}` block (looked in: {})",
		match Seen.is_empty() {
			true => String::from("none present"),

			false => Seen.join(", "),
		}
	))
}
