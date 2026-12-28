//! # LibraryStore::Test::Concept::fold_covers_every_family_and_seal_freezes_the_set: fold covers every family and seal freezes the set
//!
//! ## Contract
//!
//! - `Fn` pins the `fold_covers_every_family_and_seal_freezes_the_set` case as
//!   authored.

#[test]
fn Fn() {

	let At = Scratch("fold");

	Concept::Write(&At, &Concept::Defaults()).expect("write concepts");

	assert!(
		!Concept::Families_Without_Concept::Fn(&At).expect("gaps").is_empty()
	);

	let Folded = Concept::Fold::Fn(&At).expect("fold");

	Concept::Write(&At, &Folded).expect("write folded concepts");

	assert!(
		Concept::Families_Without_Concept::Fn(&At).expect("gaps").is_empty(),

		"every family has a concept after fold"
	);

	let Seal = Concept::Seal::Fn(&At).expect("seal");

	assert_eq!(Seal.Kind, "Concept");

	assert_eq!(Seal.Target, "concepts");

	assert_eq!(
		Seal.Value,

		serde_json::to_string(&Concept::Set_Digest::Fn(
			&Concept::Read(&At).expect("read"),
		))
		.expect("json")
	);

	LibraryStore::Build::Freeze::Write(&At, &[Seal])
		.expect("write concept freeze");

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;

use LibraryStore::Knowledge::Concept;

use crate::Support::Shared::Scratch::Fn as Scratch;
