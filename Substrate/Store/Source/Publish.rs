//! # Store::Publish: an Element says what it made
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

use std::path::Path;

use rayon::prelude::*;

use crate::Table;

/// The schema this module writes.
///
/// `dev` while the tools are still being developed: the record shape is
/// changing, and a numbered major per change would force a republish for every
/// implementation edit. The id is still checked (`Ask` refuses a schema it does
/// not write), but `dev` is not a compatibility promise - a stable release will
/// name its major, and older records are refused by name rather than
/// reinterpreted.
pub const SCHEMA:&str = "Land.Knowledge.Artefact/dev";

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
			"publish needs an element and a kind: an artefact nobody names \
			 cannot be asked for",
		));
	}

	// Resolve before digesting: the record stores the repo-relative address,
	// and an address outside the Land root is refused before any bytes are
	// read.
	let (Path, Relative) = crate::Address::Resolve(Store, At)?;

	let Digest = Digest(&Path)?;

	let Record = serde_json::json!({
		"At":Relative,
		"Digest":Digest,
		"Element":Element,
		"Kind":Kind,
		"Round":0,
		"Schema":SCHEMA,
		"Variant":Variant,
	});

	let Bytes = S!(Try(serde_json::to_vec(&Record)))?;

	// Open when the store exists, create it when it does not: `create` alone
	// would truncate a store that already holds other Elements' artefacts.
	let Inner = crate::Open::Write(Store)?;

	let Write = S!(Try(Inner.begin_write()))?;

	{
		let mut Artefacts = S!(Try(Write.open_table(Table::Artefact)))?;

		let Key = format!("{Element}/{Kind}");

		S!(Try(Artefacts.insert(Key.as_str(), Bytes.as_slice())))?;
	}

	S!(Try(Write.commit()))?;

	Ok(Published {
		At:Relative,

		Digest,

		Element:Element.to_string(),

		Kind:Kind.to_string(),

		Variant:Variant.to_string(),
	})
}

/// Remove one artefact record, if the store holds it.
///
/// Used when a fact moves from a file to a table: the record named a file that
/// no longer exists, and leaving it would make `Poll` verify a path that is
/// gone.
pub fn Forget(Store:&Path, Element:&str, Kind:&str) -> Result<bool, String> {
	if !Store.is_file() {
		return Ok(false);
	}

	let Inner = crate::Open::Write(Store)?;

	let Write = S!(Try(Inner.begin_write()))?;

	let Removed = {
		let mut At = S!(Try(Write.open_table(Table::Artefact)))?;

		let Key = format!("{Element}/{Kind}");

		// The guard borrows the table and is declared after it, so it is
		// dropped before the table - a tail-expression temporary would outlive
		// it.
		let Guard = S!(Try(At.remove(Key.as_str())))?;

		Guard.is_some()
	};

	S!(Try(Write.commit()))?;

	Ok(Removed)
}

/// The digest of everything at one address: a file, or a tree.
///
/// ## The definition, exactly
///
/// - **A file** is `SHA-256(contents)`.
/// - **A tree** is `SHA-256` over its entries in sorted relative-path order,
///   each entry contributing `path || 0x00 || hex(SHA-256(contents)) || 0x00`.
///
/// That is a Merkle fold: per-file digests composed in path order. Two
/// properties follow and both are required - the same tree hashes the same
/// **wherever it sits** (paths are relative), and the fold is order-independent
/// of any parallelism (the sort happens before the fold).
///
/// ## Breaking change, recorded deliberately
///
/// The first implementation folded the file **bytes** directly instead of their
/// digests. Same tree, different digest (`0a7a1cd7...` vs `1fb1b9c8...`). The
/// Merkle form was adopted because it is parallelisable and composable - a
/// subtree can be hashed once and reused
/// - but a record written by the byte-fold is **not comparable** with one
///   written here.
/// Two implementations of "the tree's identity" is precisely the defect this
/// crate exists to remove, so the definition lives in this comment and nowhere
/// else.
///
/// The tree walk is **parallel** because it is I/O bound: measured 2026-12-15,
/// hashing ~9,000 files serially took 2:11 at 2 % CPU - the work was waiting on
/// reads. Each file is hashed on its own thread and the results are folded **in
/// sorted order**, so the digest stays a function of the bytes rather than of
/// the schedule.
pub fn Digest(At:&Path) -> Result<String, String> {
	use sha2::Digest as _;

	if At.is_file() {
		let Bytes = S!(Context(std::fs::read(At), At.display()))?;

		let mut Hasher = sha2::Sha256::new();

		Hasher.update(&Bytes);

		return Ok(Hex(&Hasher.finalize()));
	}

	S!(Guard(At.is_dir(), format!("artefact absent: `{}`", At.display())));

	let mut Files:Vec<std::path::PathBuf> = Vec::new();

	Walk(At, At, &mut Files)?;

	// Sorted *before* hashing, so the fold below is order-independent of the
	// threads.
	Files.sort();

	// One digest per file, computed concurrently.
	let Hashed = Hash_All(At, &Files)?;

	// Fold in path order: the same tree hashes the same however the threads
	// ran.
	let mut Hasher = sha2::Sha256::new();

	for (Relative, File_Digest) in Hashed {
		Hasher.update(Relative.as_bytes());

		Hasher.update([0u8]);

		Hasher.update(File_Digest.as_bytes());

		Hasher.update([0u8]);
	}

	Ok(Hex(&Hasher.finalize()))
}

/// Hash every file concurrently, returning `(relative path, hex digest)` in
/// input order.
///
/// The pool is rayon's work-stealing pool: the cost is blocked reads, so the
/// threads are bounded to the machine's parallelism rather than to a chunk
/// count, and a slow file on one worker is stolen around by the others.
fn Hash_All(
	Root:&Path,

	Files:&[std::path::PathBuf],
) -> Result<Vec<(String, String)>, String> {
	use sha2::Digest as _;

	if Files.is_empty() {
		return Ok(Vec::new());
	}

	// Every file is one read and one hash, so the work runs on rayon's
	// work-stealing pool. The results are collected in input order and the
	// first failure in that order is the one reported, so a parallel digest
	// names the same file a sequential one would.
	let Done:Vec<Result<(String, String), String>> = Files
		.par_iter()
		.map(|Each:&std::path::PathBuf| -> Result<(String, String), String> {
			let Bytes = std::fs::read(Each)
				.map_err(|Problem| format!("{}: {Problem}", Each.display()))?;

			let mut Hasher = sha2::Sha256::new();

			Hasher.update(&Bytes);

			// The *relative path*, not the file name: two files sharing a
			// name in different directories must not collapse, or the digest
			// stops being a function of the tree's shape.
			let Relative = Each
				.strip_prefix(Root)
				.unwrap_or(Each)
				.to_string_lossy()
				.to_string();

			Ok((Relative, Hex(&Hasher.finalize())))
		})
		.collect();

	let mut Out:Vec<(String, String)> = Vec::with_capacity(Files.len());

	for Each in Done {
		Out.push(Each?);
	}

	Ok(Out)
}

/// Every file under one root, in walk order; the caller sorts.
fn Walk(
	Base:&Path,

	One:&Path,

	Into:&mut Vec<std::path::PathBuf>,
) -> Result<(), String> {
	for Each in std::fs::read_dir(One)
		.map_err(|Problem| format!("{}: {Problem}", One.display()))?
	{
		let Each =
			Each.map_err(|Problem| format!("{}: {Problem}", One.display()))?;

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
