//! # LibraryStore::Runtime::Junction: where a need meets the artefact that answers it
//!
//! ## Contract
//!
//! - A junction MUST resolve a `Poll::Need` against a `Publish::Published`
//!   record and verify the bytes: `Closed` (match and digest), `Waiting` (no
//!   match) or `Stale` (match, bytes changed).
//! - `Close` MUST resolve, ask the producer once when not closed, resolve
//!   again, and refuse by name when still not closed.
//! - A record whose bytes no longer match MUST be `Stale` naming the mismatch;
//!   a producer returning success without closing MUST be refused, never
//!   reported ready.
//! - `Junction::Fn` MUST read only the asked `Element/Kind` row through
//!   `Ask::One`; `Junction::All` reads the table once for a board.
//!
//! ## Limits
//!
//! - The store owns junction semantics; the caller owns only how to make the
//!   bytes via `Producer`.
//! - `Ask` and `Publish::Digest` are the only artefact reader and digest rule.

pub mod State;

pub mod Junction;

pub mod Board;

pub mod Producer;

pub mod All;

pub mod Close;

pub mod Resolve;

pub mod Verify;

/// Resolve one need against the store.
pub fn Fn(
	Store: &Path,

	Need: &Need<'_>,
) -> Result<Junction::JunctionJunction, String> {
	// One need names one `Element/Kind` key: read that row directly instead of
	// parsing the whole artefact table.
	let Artefacts =
		match crate::Runtime::Ask::One::Fn(Store, Need.From, Need.Kind)? {
			Some(Each) => vec![Each],

			None => Vec::new(),
		};

	Ok(Resolve::Fn(Store, &Artefacts, Need))
}

use std::path::Path;

use crate::Runtime::Poll::Need::PollNeed as Need;
