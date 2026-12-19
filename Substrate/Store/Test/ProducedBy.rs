//! # Store::Produced_By test: producer edges record a binary digest and survive an upsert

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code, unused_imports, unused_variables, unused_assignments, clippy::single_match)]

use Store::ProducedBy;

mod Support;

use Support::Fixture;

#[test]
fn RecordDigestsTheBinaryAndKeepsOtherEdges() {
	let F = Fixture::New("producedby-record");

	let Root = F.Root.clone();

	let Binary = Root.join("Maintain");

	std::fs::write(&Binary, "bin").expect("binary");

	let At = Root.join("Knowledge.redb");

	let First = ProducedBy::Record(
		&At,
		"Element/Rest/Target/Microsoft/VSCode/out/vs",
		"Rest server",
		"debug",
		&Binary,
		"lock-a",
	)
	.expect("record");

	assert_eq!(
		First.Id,
		"Element/Rest/Target/Microsoft/VSCode/out/vs/Rest server"
	);

	assert_eq!(First.Binary_Digest.len(), 64);

	let Second = ProducedBy::Record(
		&At,
		"Element/Sky/Target",
		"Sky build",
		"release",
		&Binary,
		"lock-a",
	)
	.expect("second record");

	assert_eq!(Second.Profile, "release");

	let Row =
		ProducedBy::For_Artifact(&At, "Element/Sky/Target").expect("rows");

	assert_eq!(Row.len(), 1);

	assert_eq!(Row[0].Profile, "release");

	let Row = ProducedBy::For_Artifact(
		&At,
		"Element/Rest/Target/Microsoft/VSCode/out/vs",
	)
	.expect("rows");

	assert_eq!(Row.len(), 1, "the first edge survived the second write");
}
