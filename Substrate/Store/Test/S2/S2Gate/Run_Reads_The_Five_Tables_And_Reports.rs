//! # LibraryStore::Test::S2Gate::Run_Reads_The_Five_Tables_And_Reports: Run Reads The Five Tables And Reports
//!
//! ## Contract
//!
//! - `Fn` pins the `Run_Reads_The_Five_Tables_And_Reports` case as authored.

#[test]
fn Fn() {

	let At = Scratch("s2-gate");

	S2::Family::Shape::Write(&At, &S2::Family::Shape::Defaults()).unwrap();

	S2::Family::Invocation::Write(&At, &S2::Family::Invocation::Defaults())
		.unwrap();

	S2::Family::Sequence::Write(&At, &S2::Family::Sequence::Defaults())
		.unwrap();

	S2::Family::Flow::Write(&At, &S2::Family::Flow::Defaults()).unwrap();

	S2::Family::Policy::Write(&At, &S2::Family::Policy::Defaults()).unwrap();

	assert!(
		S2::Address::Gate::Run::Fn(&At).expect("reads the tables").is_empty()
	);

	let mut Broken = S2::Family::Invocation::Defaults().remove(0);

	Broken.ID = String::from("Invocation/Broken");

	Broken.Sequence = String::from("S2Sequence/Missing");

	Broken.Digest = S2::Family::Invocation::Digest_For::Fn(&Broken);

	S2::Family::Invocation::Write(&At, &[Broken]).unwrap();

	let Issues = S2::Address::Gate::Run::Fn(&At).expect("reads the tables");

	assert!(
		Issues.iter().any(|Each| Each.contains("S2Sequence/Missing")),

		"the broken invocation is reported: {Issues:?}"
	);

	let _ = std::fs::remove_file(&At);
}

use LibraryStore::Inventory::S2;

use crate::Support::Shared::Scratch::Fn as Scratch;
