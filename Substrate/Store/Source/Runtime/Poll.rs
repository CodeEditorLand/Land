//! # LibraryStore::Runtime::Poll: answer one Element's question against the store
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

pub mod Need;

pub mod Readiness;

/// Poll the store for one Element's needs.
pub fn Fn(
	Store: &Path,

	Needs: &[Need::PollNeed<'_>],
) -> Result<Readiness::PollReadiness, String> {
	// One reader for the whole crate: the junction decides nothing about the
	// table's shape.
	let Board = crate::Runtime::Junction::All::Fn(Store, Needs)?;

	let mut Waiting: Vec<String> = Vec::new();

	for Each in &Board.Junctions {
		if Each.State
			!= crate::Runtime::Junction::State::JunctionStateEnum::Closed
		{
			Waiting.push(Each.Sentence());
		}
	}

	Ok(Readiness::PollReadiness {
		Published: Board.Published,
		Ready: Waiting.is_empty(),
		Waiting,
	})
}

use std::path::Path;
