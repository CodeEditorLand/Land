//! # Hosted::Test::Certificate::DeclaredRowsAndOutputStateMatchLedgerVocabulary: declared row construction and output state through the generic owner
//!
//! ## Contract
//!
//! - `Hosted::Certificate::Declared::{Input, Inputs, Output}` MUST classify
//!   declared rows over one caller `Vocabulary` (cleaning, pathish, build-only
//!   policy) and `Source` (`Resolver_Source`): cleaned file rows, directory rows,
//!   non-empty glob rows, `Missing` and `Symbolic` inputs, `File`/`Section`
//!   outputs, build-only policy on `Target/` paths and `Missing` outputs with an
//!   empty digest.
//! - `Hosted::Certificate::Output_State::Check` MUST return `Current` when every
//!   recorded output matches, `Missing` for an empty list or any missing output
//!   and `Changed` when a recorded digest differs.
//!
//! ## Limits
//!
//! - Temporary directory only; removed at the end.

#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = Scratch("declared-rows");

	std::fs::create_dir_all(Root.join("Tree")).expect("create tree");

	std::fs::create_dir_all(Root.join("Target")).expect("create target");

	std::fs::write(Root.join("Tree/Child.txt"), "child\n").expect("write child");

	std::fs::write(Root.join("File.txt"), "file\n").expect("write file");

	std::fs::write(Root.join("Out.txt"), "out\n").expect("write out");

	std::fs::write(Root.join("Target/Out.txt"), "build\n").expect("write build");

	let Resolver = Hosted::Certificate::Resolver::Current_Only;

	let Source = Declared::Resolver_Source::New(&Resolver);

	let Vocab = Vocabulary;

	let File = Declared::Input(&Root, &Source, &Vocab, "File.txt (note)");

	assert_eq!(File.Path, "File.txt");

	assert_eq!(File.Kind, "File");

	assert_eq!(File.SHA256, Hosted::Digest::Bytes::Fn(b"file\n"));

	assert_eq!(File.Bytes, 5);

	let Tree = Declared::Input(&Root, &Source, &Vocab, "Tree");

	assert_eq!(Tree.Kind, "Directory");

	assert_eq!(
		Tree.SHA256,
		Hosted::Digest::Tree::Directory(&Root.join("Tree")).expect("tree digest").0
	);

	let Glob = Declared::Input(&Root, &Source, &Vocab, "*.txt");

	assert_eq!(Glob.Kind, "Glob");

	assert!(!Glob.SHA256.is_empty());

	let Missing = Declared::Input(&Root, &Source, &Vocab, "Missing.txt");

	assert_eq!(Missing.Kind, "Missing");

	assert_eq!(Missing.SHA256, "");

	let Symbolic = Declared::Input(&Root, &Source, &Vocab, "SymbolicName");

	assert_eq!(Symbolic.Kind, "Symbolic");

	assert_eq!(Symbolic.SHA256, "");

	let Inputs = Declared::Inputs(&Root, &Source, &Vocab, &["Out.txt", "SymbolicName"]);

	assert_eq!(Inputs.len(), 2);

	assert_eq!(Inputs[0].Kind, "File");

	assert_eq!(Inputs[1].Kind, "Symbolic");

	let Out = Declared::Output(&Root, &Source, &Vocab, "Out.txt");

	assert_eq!(Out.Kind, "File");

	assert_eq!(Out.Policy, "CheckedIn");

	assert_eq!(Out.SHA256, Hosted::Digest::Bytes::Fn(b"out\n"));

	let Build = Declared::Output(&Root, &Source, &Vocab, "Target/Out.txt");

	assert_eq!(Build.Kind, "File");

	assert_eq!(Build.Policy, "BuildOnly");

	let Section = Declared::Output(&Root, &Source, &Vocab, "File.txt#part");

	assert_eq!(Section.Kind, "Section");

	assert_eq!(Section.Path, "File.txt#part");

	assert_eq!(Section.SHA256, Hosted::Digest::Bytes::Fn(b"file\n"));

	let Missing_Out = Declared::Output(&Root, &Source, &Vocab, "Missing.txt");

	assert_eq!(Missing_Out.Kind, "Missing");

	assert_eq!(Missing_Out.SHA256, "");

	assert_eq!(Missing_Out.Bytes, 0);

	assert_eq!(Missing_Out.Policy, "CheckedIn");

	let Outputs = vec![Hosted::Stage::Cache::Output {
		At: String::from("Out.txt"),

		Digest: Out.SHA256.clone(),
	}];

	assert_eq!(
		Hosted::Certificate::Output_State::Check(&Root, &Source, &Vocab, &Outputs),
		Hosted::Certificate::Output_State::State::Current
	);

	assert_eq!(
		Hosted::Certificate::Output_State::Check(&Root, &Source, &Vocab, &[]),
		Hosted::Certificate::Output_State::State::Missing
	);

	let Missing_Record = vec![Hosted::Stage::Cache::Output {
		At: String::from("Missing.txt"),

		Digest: String::new(),
	}];

	assert_eq!(
		Hosted::Certificate::Output_State::Check(&Root, &Source, &Vocab, &Missing_Record),
		Hosted::Certificate::Output_State::State::Missing
	);

	std::fs::write(Root.join("Out.txt"), "changed\n").expect("change out");

	assert_eq!(
		Hosted::Certificate::Output_State::Check(&Root, &Source, &Vocab, &Outputs),
		Hosted::Certificate::Output_State::State::Changed
	);

	Clean(&Root);
}

struct Vocabulary;

impl Hosted::Certificate::Declared::Vocabulary for Vocabulary {
	fn Clean(&self, Declared: &str) -> String {
		let Trimmed = Declared.trim();

		match Trimmed.find(" (") {
			Some(At) => Trimmed[..At].trim().to_string(),

			None => Trimmed.to_string(),
		}
	}

	fn Pathish(&self, Text: &str) -> bool {
		Text.contains('/') || Text.contains('.')
	}

	fn Is_Build_Only(&self, Path: &str) -> bool { Path.starts_with("Target/") }
}

use Hosted::Certificate::Declared;
