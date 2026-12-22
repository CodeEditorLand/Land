//! # LibraryStore::Test::State::Replay: replay derives the delta rows and final state
//!
//! ## Contract
//!
//! - `State::Replay::Fn(<Start>, <Steps>) -> Result` MUST derive one delta per
//!   step with chained versions, before/after digests and dirty flags, and
//!   return the final state with the same key.
//! - Every derived delta MUST pass `Delta::Validate`.
//! - `Delta::Validate` MUST refuse a delta that does not advance its version
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Covers a single document key and two-step replay; it does not cover
//!   concurrent edits or multi-document stores.
//! - No store file is opened; only pure `State`/`Delta` functions are tested.

use LibraryStore::{Delta, State};

use super::Start;

#[test]
fn a_delta_must_advance_its_version() {

	let Same = Delta::Type {
		AfterDigest:String::from("d1"),

		BeforeDigest:String::from("d0"),

		Changes:Vec::new(),

		DirtyFrom:false,

		DirtyTo:true,

		State:Start().Key(),

		VersionFrom:1,

		VersionTo:1,
	};

	assert!(Delta::Validate(std::path::Path::new(""), &Same).is_err());
}

#[test]
fn replay_derives_the_delta_rows_and_final_state() {

	let Start = Start();

	let Steps = vec![
		State::Step::Struct {
			VersionTo:2,

			Changes:vec![Delta::Change {
				StartLine:0,

				StartColumn:0,

				EndLine:0,

				EndColumn:0,

				RangeLength:0,

				Text:String::from("x"),
			}],

			AfterDigest:String::from("d1"),

			Dirty:true,
		},

		State::Step::Struct {
			VersionTo:3,

			Changes:Vec::new(),

			AfterDigest:String::from("d1"),

			Dirty:false,
		},
	];

	let (End, Deltas) =
		State::Replay::Fn(&Start, &Steps).expect("replay succeeds");

	assert_eq!(Deltas.len(), 2);

	assert_eq!((Deltas[0].VersionFrom, Deltas[0].VersionTo), (1, 2));

	assert_eq!((Deltas[1].VersionFrom, Deltas[1].VersionTo), (2, 3));

	assert_eq!(Deltas[0].BeforeDigest, "d0");

	assert_eq!(Deltas[1].BeforeDigest, "d1");

	assert_eq!((Deltas[0].DirtyFrom, Deltas[0].DirtyTo), (false, true));

	assert_eq!((Deltas[1].DirtyFrom, Deltas[1].DirtyTo), (true, false));

	assert_eq!(End.Key(), Start.Key());

	assert_eq!((End.Version, End.Dirty), (3, false));

	assert_eq!(End.ContentDigest, "d1");

	for One in &Deltas {
		assert!(Delta::Validate(std::path::Path::new(""), One).is_ok());
	}
}
