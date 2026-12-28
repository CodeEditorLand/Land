//! # LibraryStore::Test::ProducedBy::RecordDigestsTheBinaryAndKeepsOtherEdges: RecordDigestsTheBinaryAndKeepsOtherEdges
//!
//! ## Contract
//!
//! - `Fn` pins the `RecordDigestsTheBinaryAndKeepsOtherEdges` case as authored.

#[test]
fn Fn() {

	let F = Fixture::New("producedby-record");

	let Root = F.Root.clone();

	let Binary = Root.join("Maintain");

	std::fs::write(&Binary, "bin").expect("binary");

	let At = Root.join("Knowledge.redb");

	let First = ProducedBy::Record::Fn(
		&At,

		"Element/Rest/Target/Microsoft/VSCode/out/vs",

		"Rest server",

		"debug",

		&Binary,

		"lock-a",
	)
	.expect("record");

	assert_eq!(
		First.ID,

		"Element/Rest/Target/Microsoft/VSCode/out/vs/Rest server"
	);

	assert_eq!(First.Binary_Digest.len(), 64);

	assert_eq!(
		ProducedBy::Record::Fn(
			&At,

			"Element/Sky/Target",

			"Sky build",

			"release",

			&Binary,

			"lock-a",
		)
		.expect("second record")
		.Profile,

		"release"
	);

	let Row =
		ProducedBy::For_Artifact::Fn(&At, "Element/Sky/Target").expect("rows");

	assert_eq!(Row.len(), 1);

	assert_eq!(Row[0].Profile, "release");

	assert_eq!(
		ProducedBy::For_Artifact::Fn(
			&At,

			"Element/Rest/Target/Microsoft/VSCode/out/vs",
		)
		.expect("rows")
		.len(),

		1,

		"the first edge survived the second write"
	);
}

use LibraryStore::Knowledge::ProducedBy;

use crate::Support::Shared::Fixture::Struct as Fixture;
