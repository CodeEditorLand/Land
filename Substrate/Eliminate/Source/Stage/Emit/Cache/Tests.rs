//! # Eliminate::Stage::Emit::Cache::Tests: focused checks for the emit cache

use super::*;

/// A fresh scratch root with an `out/` directory for one test.
fn Scratch(Name:&str) -> PathBuf {
	let Root = std::env::temp_dir()
		.join(format!("eliminate-emit-cache-{}-{Name}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	let _ = std::fs::create_dir_all(Root.join("out"));

	Root
}

/// A cache context rooted at `Root` with `Root/cache` as the cache directory.
fn Context_For(Root:&Path) -> Context {
	Context {
		Dir:Root.join("cache"),
		Cwd:Root.to_path_buf(),
		Workspace:Root.to_path_buf(),
	}
}

/// A hex digest of `Byte` repeated 64 times.
fn Digest_Of(Byte:char) -> String { std::iter::repeat_n(Byte, 64).collect() }

/// Every factor of the key changes the input digest; path spelling does not.
#[test]
fn Key_Changes_With_Input_Path_And_Producer() {
	let Root = Scratch("key");

	let Context = Context_For(&Root);

	let At = Root.join("out/Out.rs");

	let Source = "fn f() { let X = 5; g(X); }\n";

	let Base = Key_Of(&At, Source, "Test", &Context).expect("key");

	let Other_Text =
		Key_Of(&At, "fn f() { let X = 6; g(X); }\n", "Test", &Context)
			.expect("key");

	let Other_Producer = Key_Of(&At, Source, "Other", &Context).expect("key");

	let Other_Path =
		Key_Of(&Root.join("out/Other.rs"), Source, "Test", &Context)
			.expect("key");

	assert_eq!(Base.Path, "out/Out.rs");

	assert_eq!(Base.Input.len(), 64);

	assert!(
		Base.Input
			.bytes()
			.all(|Each| Each.is_ascii_digit() || (b'a'..=b'f').contains(&Each))
	);

	assert_ne!(Base.Input, Other_Text.Input);

	assert_ne!(Base.Input, Other_Producer.Input);

	assert_ne!(Base.Input, Other_Path.Input);

	let Relative =
		Key_Of(Path::new("out/Out.rs"), Source, "Test", &Context).expect("key");

	assert_eq!(Relative.Path, "out/Out.rs");

	assert_eq!(Relative.Input, Base.Input);

	let Again = Key_Of(&At, Source, "Test", &Context).expect("key");

	assert_eq!(Again.Input, Base.Input);

	let _ = std::fs::remove_dir_all(&Root);
}

/// The manifest is sorted by path, round-trips, and ignores corrupt rows.
#[test]
fn Manifest_Sorted_Round_Trip_And_Corruption() {
	let First = Entry { Input:Digest_Of('a'), Output:Digest_Of('b') };

	let Last = Entry { Input:Digest_Of('c'), Output:Digest_Of('d') };

	let Mid = Entry { Input:Digest_Of('e'), Output:Digest_Of('f') };

	let mut Entries = BTreeMap::new();

	Entries.insert("z/Last.rs".to_string(), Last.clone());

	Entries.insert("a/First.rs".to_string(), First.clone());

	Entries.insert("m/Mid.rs".to_string(), Mid.clone());

	let Text = Render(&Entries);

	assert!(Text.starts_with(HEADER));

	let Lines:Vec<&str> = Text.lines().collect();

	assert_eq!(Lines.len(), 4);

	assert!(Lines[1].ends_with("\ta/First.rs"));

	assert!(Lines[2].ends_with("\tm/Mid.rs"));

	assert!(Lines[3].ends_with("\tz/Last.rs"));

	assert_eq!(Parse(&Text), Entries);

	assert_eq!(Render(&Parse(&Text)), Text);

	let Corrupt = format!(
		"{HEADER}not-a-row\n{}\t{}\n{}\t{}\tbad\tpath\n{}\t{}\t\n{}\t{}\t{}\n",
		Digest_Of('1'),
		Digest_Of('2'),
		Digest_Of('3'),
		Digest_Of('4'),
		Digest_Of('5'),
		Digest_Of('6'),
		Digest_Of('7'),
		Digest_Of('8'),
		"out/Short.rs",
	);

	let Parsed = Parse(&Corrupt);

	assert_eq!(Parsed.len(), 1, "only the well-formed row survives");

	assert!(Parsed.contains_key("out/Short.rs"));
}

/// The manifest is written atomically, sorted, and left untouched when
/// identical; a corrupt manifest reads as empty so every output misses.
#[test]
fn Manifest_Write_Atomic_And_Tamper_Recovery() {
	let Root = Scratch("manifest");

	let Dir = Root.join("cache");

	let At = Manifest_Path(&Dir);

	assert!(Read(&Dir).is_empty());

	let mut Entries = BTreeMap::new();

	Entries.insert(
		"out/A.rs".to_string(),
		Entry { Input:Digest_Of('1'), Output:Digest_Of('2') },
	);

	Entries.insert(
		"out/B.rs".to_string(),
		Entry { Input:Digest_Of('3'), Output:Digest_Of('4') },
	);

	Write_Manifest(&Dir, &Entries).expect("write");

	assert_eq!(std::fs::read_to_string(&At).expect("read"), Render(&Entries));

	assert_eq!(Read(&Dir), Entries);

	Write_Manifest(&Dir, &Entries).expect("again");

	assert_eq!(Read(&Dir), Entries);

	let Leftovers:Vec<String> = std::fs::read_dir(&Dir)
		.expect("dir")
		.flatten()
		.map(|Each| Each.file_name().to_string_lossy().into_owned())
		.filter(|Name| Name.contains("tmp"))
		.collect();

	assert!(Leftovers.is_empty(), "no temp files left: {Leftovers:?}");

	std::fs::write(&At, "garbage\n").expect("corrupt");

	assert!(Read(&Dir).is_empty());

	let _ = std::fs::remove_dir_all(&Root);
}

/// A hit requires a matching input digest, matching output digest and an
/// existing output file.
#[test]
fn Fresh_Requires_All_Three_Conditions() {
	let Key = Key { Path:"out/A.rs".to_string(), Input:Digest_Of('a') };

	let Entry = Entry { Input:Digest_Of('a'), Output:Digest_Of('b') };

	assert!(Fresh(Some(&Entry), &Key, Some(&Digest_Of('b'))));

	assert!(!Fresh(Some(&Entry), &Key, Some(&Digest_Of('c'))));

	assert!(!Fresh(Some(&Entry), &Key, None));

	assert!(!Fresh(None, &Key, Some(&Digest_Of('b'))));

	let Stale = Entry { Input:Digest_Of('d'), Output:Digest_Of('b') };

	assert!(!Fresh(Some(&Stale), &Key, Some(&Digest_Of('b'))));
}

/// A hit skips the inliner and the write; a missing or tampered output, a
/// changed input or a changed producer recomputes.
#[test]
fn Hit_Skips_Work_And_Changes_Recompute() {
	let Root = Scratch("flow");

	let Context = Context_For(&Root);

	let At = Root.join("out/Out.rs");

	let Input = "fn f() { let X = 5; g(X); }\n";

	let Final = "// Generated by Test; do not edit.\nfn f() { g(5); }\n";

	let Plan = Begin_At(&Context, &At, Input, "Test").expect("plan");

	assert!(!Plan.Hit, "no manifest row yet");

	let Written = super::super::Form::Fn(&At, Input, "Test").expect("form");

	assert_eq!(Written, Final);

	assert!(super::super::Save::Fn(&At, &Written).expect("save"));

	Commit(&Plan, &Final);

	assert!(Manifest_Path(&Context.Dir).exists());

	assert!(Begin_At(&Context, &At, Input, "Test").expect("plan").Hit);

	// Make the output read-only: a hit must return unchanged without writing.
	let mut Permissions = std::fs::metadata(&At).expect("stat").permissions();

	Permissions.set_readonly(true);

	std::fs::set_permissions(&At, Permissions).expect("readonly");

	assert!(
		!Write_At(&Context, &At, Input, "Test").expect("hit"),
		"a cache hit reports unchanged"
	);

	assert_eq!(std::fs::read_to_string(&At).expect("read"), Final);

	let mut Permissions = std::fs::metadata(&At).expect("stat").permissions();

	Permissions.set_readonly(false);

	std::fs::set_permissions(&At, Permissions).expect("writable");

	// A tampered output misses and is restored to the exact bytes.
	std::fs::write(&At, "tampered").expect("tamper");

	assert!(!Begin_At(&Context, &At, Input, "Test").expect("plan").Hit);

	assert!(Write_At(&Context, &At, Input, "Test").expect("restore"));

	assert_eq!(std::fs::read_to_string(&At).expect("read"), Final);

	assert!(Begin_At(&Context, &At, Input, "Test").expect("plan").Hit);

	// A missing output misses and is recreated.
	std::fs::remove_file(&At).expect("remove");

	assert!(!Begin_At(&Context, &At, Input, "Test").expect("plan").Hit);

	assert!(Write_At(&Context, &At, Input, "Test").expect("recreate"));

	assert_eq!(std::fs::read_to_string(&At).expect("read"), Final);

	assert!(Begin_At(&Context, &At, Input, "Test").expect("plan").Hit);

	// A changed input recomputes and replaces the row.
	let New_Input = "fn f() { let X = 6; g(X); }\n";

	let Plan = Begin_At(&Context, &At, New_Input, "Test").expect("plan");

	assert!(!Plan.Hit);

	let New_Final =
		super::super::Form::Fn(&At, New_Input, "Test").expect("form");

	assert!(super::super::Save::Fn(&At, &New_Final).expect("save"));

	Commit(&Plan, &New_Final);

	assert!(Begin_At(&Context, &At, New_Input, "Test").expect("plan").Hit);

	assert!(!Begin_At(&Context, &At, Input, "Test").expect("plan").Hit);

	// A changed producer recomputes.
	assert!(!Begin_At(&Context, &At, New_Input, "Other").expect("plan").Hit);

	let _ = std::fs::remove_dir_all(&Root);
}

/// A hit never runs the inliner: even input that `Form` would refuse is
/// answered from the manifest and output digest.
#[test]
fn Hit_Skips_Inliner_Even_For_Unparseable_Input() {
	let Root = Scratch("skip-inliner");

	let Context = Context_For(&Root);

	let At = Root.join("out/Bad.rs");

	let Input = "fn f( {";

	let Output = "cached bytes that need no inlining\n";

	std::fs::write(&At, Output).expect("seed output");

	let Key = Key_Of(&At, Input, "Test", &Context).expect("key");

	let mut Entries = BTreeMap::new();

	Entries.insert(
		Key.Path.clone(),
		Entry {
			Input:Key.Input.clone(),
			Output:Hosted::Digest::Bytes::Fn(Output.as_bytes()),
		},
	);

	Write_Manifest(&Context.Dir, &Entries).expect("manifest");

	assert!(
		!Write_At(&Context, &At, Input, "Test").expect("hit must not parse"),
		"a hit reports unchanged"
	);

	assert_eq!(std::fs::read_to_string(&At).expect("read"), Output);

	let _ = std::fs::remove_dir_all(&Root);
}

/// A corrupt manifest or an unwritable cache directory falls back to the
/// existing path and never fails the emit.
#[test]
fn Corrupt_Manifest_And_Unwritable_Cache_Fall_Back() {
	let Root = Scratch("fallback");

	let Context = Context_For(&Root);

	let At = Root.join("out/Out.rs");

	let Input = "fn f() { let X = 5; g(X); }\n";

	std::fs::create_dir_all(&Context.Dir).expect("cache dir");

	std::fs::write(Manifest_Path(&Context.Dir), "not a manifest\n")
		.expect("corrupt");

	assert!(!Begin_At(&Context, &At, Input, "Test").expect("plan").Hit);

	assert!(Write_At(&Context, &At, Input, "Test").expect("emit"));

	assert!(std::fs::read_to_string(&At).expect("read").contains("g(5)"));

	assert!(Begin_At(&Context, &At, Input, "Test").expect("plan").Hit);

	let Blocked = Scratch("blocked");

	std::fs::write(Blocked.join("cache"), "not a directory")
		.expect("block cache dir");

	let Blocked_Context = Context {
		Dir:Blocked.join("cache"),
		Cwd:Blocked.clone(),
		Workspace:Blocked.clone(),
	};

	let Blocked_At = Blocked.join("out/Out.rs");

	assert!(
		Write_At(&Blocked_Context, &Blocked_At, Input, "Test")
			.expect("cache failure must not fail emit")
	);

	assert!(
		std::fs::read_to_string(&Blocked_At).expect("read").contains("g(5)")
	);

	let _ = std::fs::remove_dir_all(&Root);

	let _ = std::fs::remove_dir_all(&Blocked);
}

/// Renaming or removing an output leaves the old row harmless; a new path
/// gets its own sorted row and an existing output stays a hit.
#[test]
fn Path_Change_Gets_Own_Row_And_Removed_Output_Is_A_Miss() {
	let Root = Scratch("paths");

	let Context = Context_For(&Root);

	let First = Root.join("out/A.rs");

	let Second = Root.join("out/B.rs");

	let Input = "fn f() { let X = 5; g(X); }\n";

	assert!(Write_At(&Context, &First, Input, "Test").expect("first"));

	assert!(Write_At(&Context, &Second, Input, "Test").expect("second"));

	let Entries = Read(&Context.Dir);

	assert_eq!(Entries.len(), 2);

	assert!(Entries.contains_key("out/A.rs"));

	assert!(Entries.contains_key("out/B.rs"));

	let Text =
		std::fs::read_to_string(Manifest_Path(&Context.Dir)).expect("manifest");

	let Rows:Vec<&str> =
		Text.lines().filter(|Line| !Line.starts_with('#')).collect();

	assert_eq!(Rows.len(), 2);

	assert!(Rows[0].ends_with("\tout/A.rs"));

	assert!(Rows[1].ends_with("\tout/B.rs"));

	std::fs::remove_file(&First).expect("remove A");

	assert!(!Begin_At(&Context, &First, Input, "Test").expect("plan").Hit);

	assert!(Begin_At(&Context, &Second, Input, "Test").expect("plan").Hit);

	let _ = std::fs::remove_dir_all(&Root);
}

/// One parity check: the cached path's first emit (a miss) and second emit (a
/// hit) both match the uncached `Form` + `Save` bytes exactly.
fn Parity(Name:&str, File:&str, Input:&str) {
	let Root = Scratch(Name);

	let Context = Context_For(&Root);

	let Default = Root.join("default").join(File);

	let Cached = Root.join("cached").join(File);

	std::fs::create_dir_all(Default.parent().expect("parent")).expect("dir");

	std::fs::create_dir_all(Cached.parent().expect("parent")).expect("dir");

	let Expected =
		super::super::Form::Fn(&Default, Input, "Test").expect("default form");

	super::super::Save::Fn(&Default, &Expected).expect("default save");

	assert!(Write_At(&Context, &Cached, Input, "Test").expect("cached miss"));

	assert_eq!(
		std::fs::read(&Cached).expect("cached"),
		std::fs::read(&Default).expect("default"),
		"first cached emit must be byte-identical to the default path"
	);

	assert_eq!(std::fs::read_to_string(&Cached).expect("read"), Expected);

	assert!(
		!Write_At(&Context, &Cached, Input, "Test").expect("cached hit"),
		"second emit must report unchanged"
	);

	assert_eq!(
		std::fs::read(&Cached).expect("cached"),
		std::fs::read(&Default).expect("default"),
		"hit must leave identical bytes"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

/// Representative Rust, Markdown and passthrough outputs are byte-identical to
/// the default path on both a miss and a hit.
#[test]
fn Parity_With_Default_Form_And_Save_For_Representative_Kinds() {
	Parity(
		"parity-rust",
		"Out.rs",
		"//! # Generated module\n//! Docs.\n\
		 pub fn First() -> usize {\n    let Alpha = 1usize;\n    let Beta = 2usize;\n    let Sum = Alpha + Beta;\n    Sum * 2\n}\n\
		 pub fn Second() -> usize {\n    let Shared = 7usize;\n    Shared + Shared\n}\n",
	);

	let mut Big = String::from("//! # Big generated\n");

	for Index in 0..200 {
		Big.push_str(&format!(
			"pub fn F{Index}() -> usize {{\n    let A{Index} = {Index}usize;\n    let B{Index} = A{Index} + 1;\n    B{Index} * 2\n}}\n"
		));
	}

	Parity("parity-big-rust", "Big.rs", &Big);

	Parity("parity-markdown", "Out.md", "| A | B |\n|---|---|\n| 1 | 2 |\n");

	Parity("parity-json", "Out.json", "{\"A\":1}\n");
}
