//! # Block: one `L!` input
//!
//! ## What this is
//!
//! The whole macro input: the optional `local` marker and the list of
//! declarations that follow it. The global form declares the shared lexicon;
//! the local form declares a crate's own `T!` arms.
//!
//! ## Why it exists
//!
//! One parser for both forms keeps the `local` spelling and the item grammar
//! in one place, so a local lexicon and the shared lexicon cannot accept
//! different definitions.
//!
//! ## What it refuses
//!
//! - Trailing tokens that are not a declaration: `syn` reports the span.
//! - A `local` marker after a declaration: the grammar only reads it first.

use syn::{
	Ident as SynIdent,
	parse::{Parse, ParseStream},
};

use crate::Declaration::Declaration;

/// Every item in one input, with the optional `local` marker and macro name.
pub(crate) struct Block {
	pub(crate) Local:bool,

	pub(crate) Name:Option<SynIdent>,

	pub(crate) Entry:Vec<Declaration>,
}

impl Parse for Block {
	fn parse(Input:ParseStream) -> syn::Result<Self> {
		let mut Local = false;

		let mut Name:Option<SynIdent> = None;

		if Input.peek(SynIdent) {
			let Fork = Input.fork();

			let Word:SynIdent = Fork.parse()?;

			if Word == "local" {
				let _:SynIdent = Input.parse()?;

				Local = true;

				if Input.peek(SynIdent) {
					let Fork = Input.fork();

					let Next:SynIdent = Fork.parse()?;

					let Next_Name = Next.to_string();

					if Next_Name != "atom" && Next_Name != "shape" {
						Name = Some(Input.parse()?);
					}
				}
			}
		}

		let mut Output:Vec<Declaration> = Vec::new();

		while !Input.is_empty() {
			Output.push(Input.parse()?);
		}

		Ok(Self { Local, Name, Entry:Output })
	}
}
