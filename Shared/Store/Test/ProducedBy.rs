//! # Store::Produced_By test: producer edges record a binary digest and survive an upsert

use std::path::PathBuf;

use Store::Produced_By;

fn Scratch(Name:&str) -> PathBuf {
	let At = std::env::temp_dir().join(format!(
		"land-store-producedby-{Name}-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&At);

	std::fs::create_dir_all(&At).expect("dir");

	At
}

#[test]
fn RecordDigestsTheBinaryAndKeepsOtherEdges() {
	let Root = Scratch("record");

	let Binary = Root.join("Maintain");

	std::fs::write(&Binary, "bin").expect("binary");

	let At = Root.join("Knowledge.redb");

	let First = Produced_By::Record(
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

	let Second = Produced_By::Record(
		&At,
		"Element/Sky/Target",
		"Sky build",
		"release",
		&Binary,
		"lock-a",
	)
	.expect("second record");

	assert_eq!(Second.Profile, "release");

	let Rows =
		Produced_By::For_Artifact(&At, "Element/Sky/Target").expect("rows");

	assert_eq!(Rows.len(), 1);

	assert_eq!(Rows[0].Profile, "release");

	let Rows = Produced_By::For_Artifact(
		&At,
		"Element/Rest/Target/Microsoft/VSCode/out/vs",
	)
	.expect("rows");

	assert_eq!(Rows.len(), 1, "the first edge survived the second write");

	let _ = std::fs::remove_dir_all(&Root);
}
