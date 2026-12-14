//! # Store::Publish: an Element says what it made
//!
//! ## What this is
//!
//! The write half of the loop. An Element names itself, the kind of artefact, and the
//! address it produced; this digests the bytes at that address and records them, so a
//! later `Poll` can answer from evidence rather than from a convention.
//!
//! ## Why it exists
//!
//! Without it an Element can ask but not answer, so the chain stops at "waiting".
//! Publishing from the Element - rather than from a central writer - is what removes
//! the dispatcher: the producer is the only thing that knows what it produced.
//!
//! ## What it refuses
//!
//! - An absent address: publishing a path nothing produced is a phantom mapping, and
//!   it is refused here rather than discovered by a failing package step.
//! - A digest supplied by the caller: the digest is **computed** from the bytes at the
//!   address, so an Element cannot claim an artefact it did not produce.
//! - A half-written record: the record is serialised before the transaction opens, so
//!   a failure leaves the store as it was.

use std::path::Path;

use redb::ReadableDatabase;

use crate::Table;

/// The schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Artefact/0";

/// What was published, as the store now holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Published {
	pub Element:String,

	pub Kind:String,

	pub At:String,

	pub Digest:String,

	pub Variant:String,
}

/// Publish one artefact and return the record that was written.
pub fn Fn(
	Store:&Path,

	Element:&str,

	Kind:&str,

	At:&str,

	Variant:&str,
) -> Result<Published, String> {
	if Element.is_empty() || Kind.is_empty() {
		return Err(String::from(
			"publish needs an element and a kind: an artefact nobody names cannot be asked for",
		));
	}

	let Digest = Digest(Path::new(At))?;

	let Record = serde_json::json!({
		"Schema":SCHEMA,
		"Element":Element,
		"Kind":Kind,
		"At":At,
		"Digest":Digest,
		"Variant":Variant,
		"Round":0,
	});

	let Bytes = serde_json::to_vec(&Record).map_err(|Each| format!("{Each}"))?;

	// Open when the store exists, create it when it does not: `create` alone would
	// truncate a store that already holds other Elements' artefacts.
	let Inner = match redb::Database::open(Store) {
		Ok(Each) => Each,

		Err(_) => redb::Database::create(Store)
			.map_err(|Each| format!("{}: {Each}", Store.display()))?,
	};

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut Artefacts = Write
			.open_table(Table::Artefact)
			.map_err(|Each| format!("{Each}"))?;

		let Key = format!("{Element}/{Kind}");

		Artefacts
			.insert(Key.as_str(), Bytes.as_slice())
			.map_err(|Each| format!("{Each}"))?;
	}

	Write.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Published {
		Element:Element.to_string(),

		Kind:Kind.to_string(),

		At:At.to_string(),

		Digest,

		Variant:Variant.to_string(),
	})
}

/// The digest of everything at one address: a file, or a tree.
///
/// One address, one digest: a file is hashed as its bytes, a tree as its sorted
/// relative paths and contents, so the same tree at two locations hashes the same.
pub fn Digest(At:&Path) -> Result<String, String> {
	use sha2::Digest as _;

	if At.is_file() {
		let Bytes = std::fs::read(At).map_err(|Each| format!("{}: {Each}", At.display()))?;

		let mut Hasher = sha2::Sha256::new();

		Hasher.update(&Bytes);

		return Ok(Hex(&Hasher.finalize()));
	}

	if !At.is_dir() {
		return Err(format!("artefact absent: `{}`", At.display()));
	}

	let mut Files:Vec<std::path::PathBuf> = Vec::new();

	Walk(At, At, &mut Files)?;

	Files.sort();

	let mut Hasher = sha2::Sha256::new();

	for Each in &Files {
		let Relative = Each.strip_prefix(At).unwrap_or(Each).to_string_lossy();

		let Bytes = std::fs::read(Each).map_err(|Problem| format!("{}: {Problem}", Each.display()))?;

		Hasher.update(Relative.as_bytes());

		Hasher.update([0u8]);

		Hasher.update(&Bytes);

		Hasher.update([0u8]);
	}

	Ok(Hex(&Hasher.finalize()))
}

/// Every file under one root, in walk order; the caller sorts.
fn Walk(Base:&Path, One:&Path, Into:&mut Vec<std::path::PathBuf>) -> Result<(), String> {
	for Each in std::fs::read_dir(One).map_err(|Problem| format!("{}: {Problem}", One.display()))? {
		let Each = Each.map_err(|Problem| format!("{}: {Problem}", One.display()))?;

		let Path = Each.path();

		if Path.is_dir() {
			Walk(Base, &Path, Into)?;
		} else {
			Into.push(Path);
		}
	}

	let _ = Base;

	Ok(())
}

/// Lowercase hex, so the digest is comparable as text.
fn Hex(Bytes:&[u8]) -> String {
	let mut Out = String::with_capacity(Bytes.len() * 2);

	for Each in Bytes {
		Out.push_str(&format!("{Each:02x}"));
	}

	Out
}
