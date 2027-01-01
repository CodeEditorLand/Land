//! # LibraryStore::Runtime::Publish: an Element says what it made
//!
//! ## Contract
//!
//! - An Element MUST name itself, the artefact kind and address; `Publish` MUST
//!   digest the bytes at that address and record them.
//! - An absent address MUST be refused; an address outside the Land root MUST
//!   be refused; a record is read from another Element's bytes only when they
//!   match.
//!
//! ## Limits
//!
//! - The producer is the only thing that knows what it produced; no central
//!   writer or dispatcher.
//! - `Poll` answers from evidence, not convention; `At` is repo-relative, and a
//!   path leaving the workspace is refused by name.
//! - A digest supplied by the caller MUST be refused: the digest is computed
//!   from the bytes at the address.

pub mod Forget;

pub mod Key;

pub mod Digest;

pub mod Hash_All;

pub mod Walk;

pub mod Hex;

pub mod SCHEMA;

pub mod Published;

/// Publish one artefact and return the record that was written.
pub fn Fn(
	Store: &Path,

	Element: &str,

	Kind: &str,

	At: &str,

	Variant: &str,
) -> Result<Published::PublishPublished, String> {
	if Element.is_empty() || Kind.is_empty() {
		return Err(String::from(
			"publish needs an element and a kind: an artefact nobody names \
			 cannot be asked for",
		));
	}

	// Resolve before digesting: the record stores the repo-relative address,
	// and an address outside the Land root is refused before any bytes are
	// read.
	let (Path, Relative) = Tabular::Storage::Address::Resolve::Fn(Store, At)?;

	let Digest = Digest::Fn(&Path)?;

	let Record = serde_json::json!({
		"At":Relative,
		"Digest":Digest,
		"Element":Element,
		"Kind":Kind,
		"Round":0,
		"Schema":SCHEMA::Const,
		"Variant":Variant,
	});

	let Key = crate::Runtime::Publish::Key::Fn(Element, Kind);

	let Typed = Tabular::Record::Codec::From_Value(&Key, &Record)?;

	let Bytes = S!(Try(Tabular::Record::Codec::Encode(&Typed)))?;

	// Open when the store exists, create it when it does not: `create` alone
	// would truncate a store that already holds other Elements' artefacts.
	let Inner = Tabular::Storage::Open::Access::Write::Fn(Store)?;

	let Write = S!(Try(Inner.begin_write()))?;

	{
		let mut Artefacts = S!(Try(
			Write.open_table(Table::Structure::Record::Artefact::Const)
		))?;

		S!(Try(Artefacts.insert(Key.as_str(), Bytes.as_slice())))?;
	}

	S!(Try(Write.commit()))?;

	Ok(Published::PublishPublished {
		At: Relative,

		Digest,

		Element: Element.to_string(),

		Kind: Kind.to_string(),

		Variant: Variant.to_string(),
	})
}

use std::path::Path;

use rayon::prelude::*;
use Tabular::Storage::Table;
