//! # LibraryStore::Poll: answer one Element's question against the store
//!
//! ## Contract
//!
//! - `Poll` MUST read the artefacts table, compare it with the consumer's
//!   declared needs, and report readiness.
//! - An absent store MUST be refused by name; a row that does not decode MUST
//!   be reported, never skipped.
//! - A record whose bytes no longer match its digest MUST be refused; a
//!   half-written tree is not readiness.
//!
//! ## Limits
//!
//! - Resolution and byte checks live in `Junction`; this module is the
//!   consumer's reading of that board.
//! - The macro generates data; this function does the work.

use std::path::Path;

/// One artefact an Element requires.
///
/// Three fields and no more: an empty `Variant` means "any variant", which is
/// how a producer that ships one tree for every flavour satisfies a
/// variant-specific consumer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Need<'a> {

	pub From:&'a str,

	pub Kind:&'a str,

	pub Variant:&'a str,
}

/// What the store says about one Element's needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Readiness {

	/// True when every need is satisfied.
	pub Ready:bool,

	/// The unsatisfied needs, as `producer/kind`, with the constraint when one
	/// was stated - a refusal that names only the kind cannot say what was
	/// wrong.
	pub Waiting:Vec<String>,

	/// How many artefacts the store holds in total.
	pub Published:usize,
}

/// Poll the store for one Element's needs.
pub fn Fn(Store:&Path, Needs:&[Need<'_>]) -> Result<Readiness, String> {

	// One reader for the whole crate: the junction decides nothing about the
	// table's shape.
	let Board = crate::Junction::All(Store, Needs)?;

	let mut Waiting:Vec<String> = Vec::new();

	for Each in &Board.Junctions {
		if Each.State != crate::Junction::State::Closed {
			Waiting.push(Each.Sentence());
		}
	}

	Ok(Readiness {
		Published:Board.Published,
		Ready:Waiting.is_empty(),
		Waiting,
	})
}
