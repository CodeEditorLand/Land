//! # LibraryStore::Test::State::Replay::replay_derives_the_delta_rows_and_final_state: replay derives the delta rows and final state
//!
//! ## Contract
//!
//! - `Fn` pins the `replay_derives_the_delta_rows_and_final_state` case as authored.

#[test]
fn Fn() {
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

use LibraryStore::Lifecycle::Delta;
use LibraryStore::Lifecycle::State;
use crate::Support::Lifecycle::State::Start::Fn as Start;
use crate::Support::Lifecycle::State::Step::Fn as Step;
