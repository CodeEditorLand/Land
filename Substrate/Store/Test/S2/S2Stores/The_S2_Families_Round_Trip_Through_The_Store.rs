//! # LibraryStore::Test::S2Stores::The_S2_Families_Round_Trip_Through_The_Store: The S2 Families Round Trip Through The Store
//!
//! ## Contract
//!
//! - `Fn` pins the `The_S2_Families_Round_Trip_Through_The_Store` case as
//!   authored.

#[test]
fn Fn() {

	let At = Scratch("s2-stores");

	S2::Family::Shape::Write(&At, &S2::Family::Shape::Defaults())
		.expect("writes shapes");

	S2::Family::Invocation::Write(&At, &S2::Family::Invocation::Defaults())
		.expect("writes invocations");

	S2::Family::Sequence::Write(&At, &S2::Family::Sequence::Defaults())
		.expect("writes sequences");

	S2::Family::Flow::Write(&At, &S2::Family::Flow::Defaults())
		.expect("writes flows");

	S2::Family::Link::Write(&At, &S2::Family::Link::Defaults())
		.expect("writes links");

	assert_eq!(S2::Family::Shape::Read(&At).expect("reads shapes").len(), 1);

	assert_eq!(
		S2::Family::Invocation::Read(&At).expect("reads invocations").len(),

		1
	);

	assert_eq!(
		S2::Family::Sequence::Read(&At).expect("reads sequences").len(),

		1
	);

	assert_eq!(S2::Family::Flow::Read(&At).expect("reads flows").len(), 1);

	assert_eq!(S2::Family::Link::Read(&At).expect("reads links").len(), 1);

	let _ = std::fs::remove_file(&At);
}

use std::path::Path;

use LibraryStore::Inventory::S2;

use crate::Support::Shared::Scratch::Fn as Scratch;
