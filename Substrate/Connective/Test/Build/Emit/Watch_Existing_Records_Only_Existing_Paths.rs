//! # Connective::Test::Build::Emit::Watch_Existing_Records_Only_Existing_Paths: `Watch_Existing` records existing files and directories (deduplicated) and skips a missing path so Cargo never reruns the build script

/// `Watch_Existing` records existing files and directories (deduplicated) and
/// skips a missing path so Cargo never reruns the build script every build.
#[test]
fn Fn() {
	let Root = TestSupport::Scratch::Dir::Fn("land-watch-existing", "tree");

	let Existing_File = Root.join("Existing.rs");

	let Existing_Dir = Root.join("Source");

	std::fs::create_dir_all(&Existing_Dir).expect("dir");

	std::fs::write(&Existing_File, "pub const Value:u32 = 1;\n").expect("file");

	let File_Text = Existing_File.display().to_string();

	let Dir_Text = Existing_Dir.display().to_string();

	let Missing_Text = Root.join("Missing.rs").display().to_string();

	let mut Record = Build::New();

	Record.Watch_Existing(&File_Text);

	Record.Watch_Existing(&File_Text);

	Record.Watch_Existing(&Dir_Text);

	Record.Watch_Existing(&Missing_Text);

	assert_eq!(Record.Rerun, vec![File_Text.clone(), Dir_Text.clone()]);

	let Lines = Record.Lines();

	assert!(Lines.contains(&format!("cargo:rerun-if-changed={File_Text}")));

	assert!(Lines.contains(&format!("cargo:rerun-if-changed={Dir_Text}")));

	assert!(!Lines.iter().any(|Each| Each.contains("Missing.rs")));

	TestSupport::Scratch::Clean::Fn(&Root);
}

use Compositional::Build::Build::BuildBuild as Build;
