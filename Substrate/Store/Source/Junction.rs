//! # LibraryStore::Junction: where a need meets the artefact that answers it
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
//!
//! ## Limits
//!
//! - The store owns junction semantics; the caller owns only how to make the
//!   bytes via `Producer`.
//! - `Ask` and `Publish::Digest` are the only artefact reader and digest rule.

use std::path::Path;

use crate::Poll::Need;

/// What a junction is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {

	/// A matching artefact exists and its bytes hash to the recorded digest.
	Closed,

	/// No matching artefact is published.
	Waiting,

	/// A matching artefact is published, but its bytes no longer match.
	Stale,
}

impl State {

	/// The state as the word a refusal prints.
	pub fn Word(&self) -> &'static str {
		match self {
			State::Closed => "closed",

			State::Waiting => "waiting",

			State::Stale => "stale",
		}
	}
}

/// One resolved junction: the consumer's need, the producer's record, and the
/// state the bytes put it in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Junction {

	pub From:String,

	pub Kind:String,

	pub Variant:String,

	pub At:Option<String>,

	pub Digest:Option<String>,

	pub State:State,

	pub Why:Option<String>,
}

impl Junction {

	/// The need as one label: `producer/kind`, with the variant constraint
	/// when one was stated.
	pub fn Label(&self) -> String {
		if self.Variant.is_empty() {
			format!("{}/{}", self.From, self.Kind)
		} else {
			format!("{}/{} (variant {})", self.From, self.Kind, self.Variant)
		}
	}

	/// The label and the reason, when there is one: the text a waiting
	/// consumer prints.
	pub fn Sentence(&self) -> String {
		match &self.Why {
			Some(Why) => format!("{} ({Why})", self.Label()),

			None => self.Label(),
		}
	}
}

/// The board: every junction for one consumer's needs, and how many artefacts
/// the store holds in total.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {

	pub Junctions:Vec<Junction>,

	pub Published:usize,
}

/// The producer side of a junction.
///
/// The seam: the consumer or assembler supplies the producer, the store owns
/// the junction. A producer realizes the bytes at the address it will publish
/// and calls `Publish`; it cannot fabricate the record.
pub trait Producer {

	fn Produce(&self, Need:Need<'_>, Store:&Path) -> Result<(), String>;
}

/// Resolve one need against the store.
pub fn Fn(Store:&Path, Need:&Need<'_>) -> Result<Junction, String> {

	// One reader for the whole crate: `Junction` decides nothing about the
	// table's shape.
	let Artefacts = crate::Ask::Fn(Store)?;

	Ok(Resolve(Store, &Artefacts, Need))
}

/// Resolve every need against the store, reading the artefact table once.
pub fn All(Store:&Path, Needs:&[Need<'_>]) -> Result<Board, String> {

	let Artefacts = crate::Ask::Fn(Store)?;

	let Published = Artefacts.len();

	let Junctions:Vec<Junction> =
		Needs.iter().map(|Each| Resolve(Store, &Artefacts, Each)).collect();

	Ok(Board { Junctions, Published })
}

/// Close one junction: resolve; when it is not closed, ask the producer to
/// realize it once; resolve again; refuse by name when it is still not closed.
pub fn Close(
	Store:&Path,

	Need:&Need<'_>,

	Producer:&dyn Producer,
) -> Result<Junction, String> {

	let First = Fn(Store, Need)?;

	if First.State == State::Closed {
		return Ok(First);
	}

	Producer.Produce(*Need, Store)?;

	let Second = Fn(Store, Need)?;

	if Second.State == State::Closed {
		return Ok(Second);
	}

	Err(format!(
		"junction `{}` is still {} after the producer ran",

		Second.Sentence(),

		Second.State.Word()
	))
}

/// Resolve one need against an already-read artefact table.
fn Resolve(
	Store:&Path,

	Artefacts:&[crate::Publish::Published],

	Need:&Need<'_>,
) -> Junction {

	let One = |State:State,

	           At:Option<String>,

	           Digest:Option<String>,

	           Why:Option<String>| {
		Junction {
			At,

			Digest,

			From:Need.From.to_string(),

			Kind:Need.Kind.to_string(),

			State,

			Variant:Need.Variant.to_string(),

			Why,
		}
	};

	// An artefact matches a need when the producer and kind agree and the
	// variants agree - empty on either side meaning "any".
	let Found = Artefacts.iter().find(|One| {
		One.Element == Need.From
			&& One.Kind == Need.Kind
			&& (Need.Variant.is_empty()
				|| One.Variant.is_empty()
				|| One.Variant == Need.Variant)
	});

	let Found = S!(Let_Some(Found, Found, {
		return One(State::Waiting, None, None, None);
	}));

	// A record is a claim about bytes, not the bytes themselves. Verify that
	// the address still hashes to the digest that was recorded: a killed build
	// leaves a half-written tree while the record still names the previous
	// digest, and proceeding on it would ship corruption.
	match Verify(Store, Found) {
		Ok(()) => {
			One(
				State::Closed,

				Some(Found.At.clone()),

				Some(Found.Digest.clone()),

				None,
			)
		},

		Err(Why) => {
			One(
				State::Stale,

				Some(Found.At.clone()),

				Some(Found.Digest.clone()),

				Some(Why),
			)
		},
	}
}

/// Check that the bytes at one record's address still hash to its digest.
///
/// The stored address is located against the Land root - the same root
/// `Publish` wrote it relative to - so a record can be read from wherever the
/// consumer runs.
fn Verify(Store:&Path, One:&crate::Publish::Published) -> Result<(), String> {

	let Path = Tabular::Address::Locate(Store, &One.At)?;

	let Actual = crate::Publish::Digest(&Path)
		.map_err(|Why| format!("address unreadable: {Why}"))?;

	if Actual != One.Digest {
		let Short = |Text:&str| -> String { Text.chars().take(12).collect() };

		return Err(format!(
			"digest mismatch: record {}, bytes {}",

			Short(&One.Digest),

			Short(&Actual)
		));
	}

	Ok(())
}
