//! # LibraryStore::Build::Check::Run::Evidence::Turn_Chain_Consistent: each session's Model turns form a contiguous chain
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: groups `Model` turns by
//!   session, sorts by sequence and reports `Turn_Chain_Consistent` for a gap,
//!   a sequence not starting at 1, or an empty input/output digest.
//!
//! ## Limits
//!
//! - Digests are not compared across turns: other writers may move the store.

/// Each session's Model turns form a contiguous chain.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// A recorded session is a chain: Model turns are numbered contiguously and
	// carry their input and output digests (external writes may move the store
	// between turns, so equality across turns is not required).
	let mut Turns_By_Session:BBTreeMap<String, Vec<crate::Knowledge::Turn::Type>> =
		BBTreeMap::new();

	for One in S!(crate::Knowledge::Turn::Read(Store) |> Default) {
		if One.Side != "Model" {
			continue;
		}

		Turns_By_Session.entry(One.Session.clone()).or_default().push(One);
	}

	for (Session, Rows) in &mut Turns_By_Session {
		Rows.sort_by_key(|Each| Each.Seq);

		// A session records turns from sequence 1 with no gaps. The digests
		// are state digests at the boundary of each turn, so they are not
		// required to equal across turns: other writers (or another
		// session) can change the store between two recorded turns.
		for (Index, Turn) in Rows.iter().enumerate() {
			if Turn.Seq != ((Index + 1) as u64)
				|| Turn.Input_Digest.is_empty()
				|| Turn.Output_Digest.is_empty()
			{
				Out.push(One(
					"Turn_Chain_Consistent",
					&format!("{}#{}", Session, Turn.Seq),
					"Error",
					"turn sequence is not contiguous from 1 or a digest is \
					 missing",
				));
			}
		}
	}

	Ok(Out)
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use super::super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::super::One::Fn as One;
