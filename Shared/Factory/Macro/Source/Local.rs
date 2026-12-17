//! # FactoryMacro::Local: generic local-lexeme expansion
//!
//! ## What this is
//!
//! `Local!(V, Alias_Text(...))` reads the calling crate's `L! { local V ... }`
//! block, compiles it with `Lexicon`, and expands the call through the same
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
//! - Any unknown shape/atom, wrong arity or malformed pipe from Lexicon.

use std::{cell::RefCell, collections::HashMap, path::Path, rc::Rc};

use proc_macro::TokenStream;
use proc_macro2::TokenStream as Stream;
use syn::{
	Ident as SynIdent,
	Token,
	parse::{Parse, ParseStream},
};
use Lexicon::Piece::{From_Stream, To_Stream};
use Lexicon::Table::Table;

use crate::Error;

/// Expand one local lexeme call.
pub(crate) fn Fn(Input:TokenStream) -> TokenStream {
	let Stream = Stream::from(Input);

	match Expand(Stream) {
		Ok(Output) => Output.into(),

		Err(Why) => Error::Fn(Why),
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

thread_local! {
	static LOCAL:RefCell<HashMap<String, Rc<Table>>> =
		RefCell::new(HashMap::new());
}

fn Local_Table(Name:&str) -> Result<Rc<Table>, String> {
	LOCAL.with(|Cell| {
		if let Some(Table) = Cell.borrow().get(Name) {
			return Ok(Rc::clone(Table));
		}

		let Root = std::env::var("CARGO_MANIFEST_DIR").map_err(|Why| {
			format!("FactoryMacro::Local! needs CARGO_MANIFEST_DIR: {Why}")
		})?;

		let Local = Factory::Local::Find(Path::new(&Root), Name)?;

		let Global = crate::Compile::Fn()?;

		let Table = Rc::new(Global.Merge(&Local).Neutral());

		Cell.borrow_mut().insert(Name.to_string(), Rc::clone(&Table));

		Ok(Table)
	})
}
