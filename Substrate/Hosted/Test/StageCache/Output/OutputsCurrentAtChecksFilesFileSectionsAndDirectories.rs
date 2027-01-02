//! Hosted::Test::StageCache::Output::OutputsCurrentAtChecksFilesFileSectionsAndDirectories: generic output checker over files, sections and directories
//!
//! ## Contract
//!
//! - `Fn`: the generic checker accepts current file, file-section and
//!   directory rows, reports changed/missing states, and returns `Missing`
//!   for section/virtual rows it cannot verify.

/// The generic checker verifies file, file-section and directory rows.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = crate::Harness::Temporary::Fn("outputs-current");

	let File_At = "Generated/File.txt";

	let Section_At = "Generated/Policy.ts#RouteFacts";

	let Dir_At = "Generated/Tree";

	std::fs::create_dir_all(Root.join("Generated").join("Tree"))
		.expect("create directories");

	std::fs::write(Root.join(File_At), b"file").expect("write file");

	std::fs::write(Root.join("Generated").join("Policy.ts"), b"policy")
		.expect("write policy");

	std::fs::write(Root.join(Dir_At).join("Item.txt"), b"item")
		.expect("write item");

	let Outputs = vec![
		Output {
			At: File_At.to_string(),

			Digest: Hosted::Digest::Bytes::Fn(b"file"),
		},
		Output {
			At: Section_At.to_string(),

			Digest: Hosted::Digest::Bytes::Fn(b"policy"),
		},
		Output {
			At: Dir_At.to_string(),

			Digest: Hosted::Digest::Tree::Directory(&Root.join(Dir_At))
				.expect("tree digest")
				.0,
		},
	];

	assert_eq!(Outputs_Current_At(&Root, &Outputs), Output_State::Current);

	assert_eq!(
		Outputs_Current_At(
			&Root,
			&[Output {
				At: String::from("Target/Knowledge.redb#DerivedStateAuthority"),

				Digest: Hosted::Digest::Bytes::Fn(b"x"),
			}]
		),
		Output_State::Missing
	);

	assert_eq!(
		Outputs_Current_At(
			&Root,
			&[Output {
				At: String::from("derivation:Test#Output"),

				Digest: Hosted::Digest::Bytes::Fn(b"x"),
			}]
		),
		Output_State::Missing
	);

	std::fs::write(Root.join(File_At), b"other").expect("change file");

	assert_eq!(Outputs_Current_At(&Root, &Outputs), Output_State::Changed);

	std::fs::write(Root.join(File_At), b"file").expect("restore file");

	std::fs::write(Root.join("Generated").join("Policy.ts"), b"other")
		.expect("change policy");

	assert_eq!(Outputs_Current_At(&Root, &Outputs), Output_State::Changed);

	std::fs::write(Root.join("Generated").join("Policy.ts"), b"policy")
		.expect("restore policy");

	std::fs::write(Root.join(Dir_At).join("Item.txt"), b"other")
		.expect("change item");

	assert_eq!(Outputs_Current_At(&Root, &Outputs), Output_State::Changed);

	std::fs::remove_file(Root.join(Dir_At).join("Item.txt"))
		.expect("remove item");

	assert_eq!(Outputs_Current_At(&Root, &Outputs), Output_State::Missing);

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Stage::Cache::{
	Output,
	Output_State,
	Outputs_Current_At,
};
