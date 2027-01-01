//! # Eliminate::Stage::Emit::Cache::Tests: focused checks for the emit cache

use super::*;

/// A fresh scratch root with an `out/` directory for one test.
fn Scratch(Name: &str) -> PathBuf {
	let Root = TestSupport::Scratch::Dir::Fn("eliminate-emit-cache", Name);

	let _ = std::fs::create_dir_all(Root.join("out"));

	Root
}

/// A cache context rooted at `Root` with explicit limits and fresh counters.
fn Context_With(Root: &Path, Limits: Limits) -> Context {
	Context {
		Dir: Root.join("cache"),

		CWD: Root.to_path_buf(),

		Workspace: Root.to_path_buf(),

		Limits,

		Counters: Arc::new(Counters::default()),
	}
}

/// A cache context rooted at `Root` with `Root/cache` as the cache directory.
fn Context_For(Root: &Path) -> Context { Context_With(Root, Limits::default()) }

/// Limits with every size/age/entry cap disabled and immediate hit refresh.
fn Uncapped() -> Limits {
	Limits {
		Max_Entries: 0,

		Max_Age: None,

		Max_Bytes: None,

		Refresh: std::time::Duration::ZERO,
		..Limits::default()
	}
}

/// Write one passthrough `.json` output through the cache; its bytes equal the
/// input exactly, so tests control output sizes.
fn Emit(Context: &Context, Root: &Path, Name: &str, Input: &str) -> PathBuf {
	let At = Root.join("out").join(Name);

	Write_At(Context, &At, Input, "Test").expect("emit");

	At
}

/// Read the record row for `Path`.
fn Row(Context: &Context, Path: &str) -> Entry {
	Read(&Context.Dir).get(Path).cloned().expect("row")
}

/// Set one row's last-used timestamp directly.
fn Set_Used(Context: &Context, Path: &str, Used: u64) {
	let Row = Read(&Context.Dir).get(Path).cloned().expect("row");

	let Manager = Manager_For(Context);

	let Key = Hosted::Cache::Key::Key::Of(NAMESPACE, Path, FORMAT, &Row.Input)
		.expect("manager key");

	Manager
		.Write_At(
			&Key,
			&Payload { Input: Row.Input.clone(), Output: Row.Output.clone() },
			Used,
		)
		.expect("rewrite row");
}

/// Set a file's modification time to `Age` seconds before now.
fn Age_File(At: &Path, Age: u64) {
	std::fs::OpenOptions::new()
		.write(true)
		.open(At)
		.expect("open")
		.set_modified(
			std::time::SystemTime::now() - std::time::Duration::from_secs(Age),
		)
		.expect("set mtime");
}

/// A hex digest of `Byte` repeated 64 times.
fn Digest_Of(Byte: char) -> String { std::iter::repeat_n(Byte, 64).collect() }

/// Every factor of the key changes the input digest; path spelling does not.
#[test]
fn Change_Key_With_Input_Path_And_Producer() {
	let Root = Scratch("key");

	let Context = Context_For(&Root);

	let At = Root.join("out/Out.rs");

	let Source = "fn f() { let X = 5; g(X); }\n";

	let Base = Key_Of(&At, Source, "Test", &Context).expect("key");

	assert_eq!(Base.Path, "out/Out.rs");

	assert_eq!(Base.Input.len(), 64);

	assert!(
		Base.Input
			.bytes()
			.all(|Each| Each.is_ascii_digit() || (b'a'..=b'f').contains(&Each))
	);

	assert_ne!(
		Base.Input,
		Key_Of(&At, "fn f() { let X = 6; g(X); }\n", "Test", &Context)
			.expect("key")
			.Input
	);

	assert_ne!(
		Base.Input,
		Key_Of(&At, Source, "Other", &Context).expect("key").Input
	);

	assert_ne!(
		Base.Input,
		Key_Of(&Root.join("out/Other.rs"), Source, "Test", &Context)
			.expect("key")
			.Input
	);

	let Relative =
		Key_Of(Path::new("out/Out.rs"), Source, "Test", &Context).expect("key");

	assert_eq!(Relative.Path, "out/Out.rs");

	assert_eq!(Relative.Input, Base.Input);

	assert_eq!(
		Key_Of(&At, Source, "Test", &Context).expect("key").Input,
		Base.Input
	);

	let _ = std::fs::remove_dir_all(&Root);
}

/// Records round-trip through the shared manager in path order and ignore
/// corrupt or invalid payloads.
#[test]
fn Round_Trip_Sorted_Manifest_And_Recover_Corruption() {
	let Root = Scratch("records");

	let Context = Context_For(&Root);

	let Dir = Context.Dir.clone();

	assert!(Read(&Dir).is_empty());

	let First =
		Entry { Input: Digest_Of('a'), Output: Digest_Of('b'), Used: 11 };

	let Last =
		Entry { Input: Digest_Of('c'), Output: Digest_Of('d'), Used: 33 };

	let Mid = Entry { Input: Digest_Of('e'), Output: Digest_Of('f'), Used: 22 };

	let Manager = Manager_For(&Context);

	for (Path, Row) in
		[("z/Last.rs", &Last), ("a/First.rs", &First), ("m/Mid.rs", &Mid)]
	{
		let Key =
			Hosted::Cache::Key::Key::Of(NAMESPACE, Path, FORMAT, &Row.Input)
				.expect("key");

		Manager
			.Write_At(
				&Key,
				&Payload {
					Input: Row.Input.clone(),
					Output: Row.Output.clone(),
				},
				Row.Used,
			)
			.expect("write record");
	}

	let Entries = Read(&Dir);

	assert_eq!(
		Entries.keys().map(String::as_str).collect::<Vec<_>>(),
		vec!["a/First.rs", "m/Mid.rs", "z/Last.rs"]
	);

	assert_eq!(Entries["a/First.rs"], First);

	assert_eq!(Entries["m/Mid.rs"], Mid);

	assert_eq!(Entries["z/Last.rs"], Last);

	// Wrongly typed payload is ignored.
	let First_Key = Hosted::Cache::Key::Key::Of(
		NAMESPACE,
		"a/First.rs",
		FORMAT,
		&First.Input,
	)
	.expect("key");

	Manager
		.Write(&First_Key, &serde_json::json!({"Input":7}))
		.expect("wrong type");

	let Entries = Read(&Dir);

	assert_eq!(Entries.len(), 2);

	assert!(!Entries.contains_key("a/First.rs"));

	// Non-canonical digest in an otherwise typed payload is ignored.
	Manager
		.Write(
			&First_Key,
			&Payload { Input: "not-hex".to_string(), Output: Digest_Of('b') },
		)
		.expect("bad digest");

	assert!(!Read(&Dir).contains_key("a/First.rs"));

	// A corrupt entry file is ignored and never trusted.
	let Mid_Key =
		Hosted::Cache::Key::Key::Of(NAMESPACE, "m/Mid.rs", FORMAT, &Mid.Input)
			.expect("key");

	std::fs::write(Dir.join(Mid_Key.Relative_Path()), b"not an entry")
		.expect("corrupt entry");

	assert!(!Read(&Dir).contains_key("m/Mid.rs"));

	let _ = std::fs::remove_dir_all(&Root);
}

/// Record writes are atomic through the shared manager, leave no temp files
/// behind, and a corrupt entry is a miss that is rewritten.
#[test]
fn Write_Manifest_Atomically_And_Recover_Tamper() {
	let Root = Scratch("manifest");

	let Context = Context_For(&Root);

	let Dir = Context.Dir.clone();

	assert!(Read(&Dir).is_empty());

	let Manager = Manager_For(&Context);

	let A = Entry { Input: Digest_Of('1'), Output: Digest_Of('2'), Used: 7 };

	let B = Entry { Input: Digest_Of('3'), Output: Digest_Of('4'), Used: 8 };

	for (Path, Row) in [("out/A.rs", &A), ("out/B.rs", &B)] {
		let Key =
			Hosted::Cache::Key::Key::Of(NAMESPACE, Path, FORMAT, &Row.Input)
				.expect("key");

		Manager
			.Write_At(
				&Key,
				&Payload {
					Input: Row.Input.clone(),
					Output: Row.Output.clone(),
				},
				Row.Used,
			)
			.expect("write");
	}

	let Entries = Read(&Dir);

	assert_eq!(Entries.len(), 2);

	assert_eq!(Entries["out/A.rs"], A);

	assert_eq!(Entries["out/B.rs"], B);

	let Leftovers: Vec<String> = std::fs::read_dir(&Dir)
		.expect("dir")
		.flatten()
		.map(|Each| Each.file_name().to_string_lossy().into_owned())
		.filter(|Name| Name.contains("tmp"))
		.collect();

	assert!(Leftovers.is_empty(), "no temp files left: {Leftovers:?}");

	let A_Key =
		Hosted::Cache::Key::Key::Of(NAMESPACE, "out/A.rs", FORMAT, &A.Input)
			.expect("key");

	std::fs::write(Dir.join(A_Key.Relative_Path()), b"garbage\n")
		.expect("corrupt");

	let Entries = Read(&Dir);

	assert_eq!(Entries.len(), 1);

	assert!(!Entries.contains_key("out/A.rs"));

	let _ = std::fs::remove_dir_all(&Root);
}

/// A hit requires a matching input digest, matching output digest and an
/// existing output file.
#[test]
fn Require_All_Three_Freshness_Conditions() {
	let Key = Key { Path: "out/A.rs".to_string(), Input: Digest_Of('a') };

	let Entry =
		Entry { Input: Digest_Of('a'), Output: Digest_Of('b'), Used: 0 };

	assert!(Fresh(Some(&Entry), &Key, Some(&Digest_Of('b'))));

	assert!(!Fresh(Some(&Entry), &Key, Some(&Digest_Of('c'))));

	assert!(!Fresh(Some(&Entry), &Key, None));

	assert!(!Fresh(None, &Key, Some(&Digest_Of('b'))));

	assert!(!Fresh(
		Some(&Entry { Input: Digest_Of('d'), Output: Digest_Of('b'), Used: 0 }),
		&Key,
		Some(&Digest_Of('b'))
	));
}

/// A hit skips the inliner and the write; a missing or tampered output, a
/// changed input or a changed producer recomputes.
#[test]
fn Skip_Work_On_Hit_And_Recompute_On_Change() {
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

	assert!(!Read(&Context.Dir).is_empty());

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
/// answered from the recorded entry and output digest.
#[test]
fn Skip_Inliner_On_Hit_Even_For_Unparseable_Input() {
	let Root = Scratch("skip-inliner");

	let Context = Context_For(&Root);

	let At = Root.join("out/Bad.rs");

	let Input = "fn f( {";

	let Output = "cached bytes that need no inlining\n";

	std::fs::write(&At, Output).expect("seed output");

	let Key = Key_Of(&At, Input, "Test", &Context).expect("key");

	let Manager = Manager_For(&Context);

	let Manager_Key = Manager_Key(&Key).expect("manager key");

	Manager
		.Write_At(
			&Manager_Key,
			&Payload {
				Input: Key.Input.clone(),
				Output: Hosted::Digest::Bytes::Fn(Output.as_bytes()),
			},
			1,
		)
		.expect("seed record");

	assert!(
		!Write_At(&Context, &At, Input, "Test").expect("hit must not parse"),
		"a hit reports unchanged"
	);

	assert_eq!(std::fs::read_to_string(&At).expect("read"), Output);

	let _ = std::fs::remove_dir_all(&Root);
}

/// A corrupt entry or an unwritable cache directory falls back to the
/// existing path and never fails the emit.
#[test]
fn Fall_Back_On_Corrupt_Manifest_And_Unwritable_Cache() {
	let Root = Scratch("fallback");

	let Context = Context_For(&Root);

	let At = Root.join("out/Out.rs");

	let Input = "fn f() { let X = 5; g(X); }\n";

	std::fs::create_dir_all(&Context.Dir).expect("cache dir");

	// The retired manifest file is inert; a corrupt manager entry is a miss.
	std::fs::write(Context.Dir.join("manifest.tsv"), "not a manifest\n")
		.expect("corrupt");

	assert!(!Begin_At(&Context, &At, Input, "Test").expect("plan").Hit);

	assert!(Write_At(&Context, &At, Input, "Test").expect("emit"));

	assert!(std::fs::read_to_string(&At).expect("read").contains("g(5)"));

	assert!(Begin_At(&Context, &At, Input, "Test").expect("plan").Hit);

	let Key = Key_Of(&At, Input, "Test", &Context).expect("key");

	let Manager_Key = Manager_Key(&Key).expect("manager key");

	std::fs::write(Context.Dir.join(Manager_Key.Relative_Path()), b"corrupt")
		.expect("corrupt entry");

	assert!(
		!Begin_At(&Context, &At, Input, "Test").expect("plan").Hit,
		"a corrupt entry is a plain miss"
	);

	assert!(
		!Write_At(&Context, &At, Input, "Test").expect("rewrite"),
		"the corrupt entry is rewritten and the identical output reports unchanged"
	);

	assert!(Begin_At(&Context, &At, Input, "Test").expect("plan").Hit);

	let Blocked = Scratch("blocked");

	std::fs::write(Blocked.join("cache"), "not a directory")
		.expect("block cache dir");

	let Blocked_At = Blocked.join("out/Out.rs");

	assert!(
		Write_At(
			&Context {
				Dir: Blocked.join("cache"),
				CWD: Blocked.clone(),
				Workspace: Blocked.clone(),
				Limits: Limits::default(),
				Counters: Arc::new(Counters::default()),
			},
			&Blocked_At,
			Input,
			"Test"
		)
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
fn Give_Path_Change_Its_Own_Row_And_Miss_Removed_Output() {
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

	assert_eq!(
		Entries.keys().map(String::as_str).collect::<Vec<_>>(),
		vec!["out/A.rs", "out/B.rs"]
	);

	std::fs::remove_file(&First).expect("remove A");

	assert!(!Begin_At(&Context, &First, Input, "Test").expect("plan").Hit);

	assert!(Begin_At(&Context, &Second, Input, "Test").expect("plan").Hit);

	let _ = std::fs::remove_dir_all(&Root);
}

/// One parity check: the cached path's first emit (a miss) and second emit (a
/// hit) both match the uncached `Form` + `Save` bytes exactly.
fn Parity(Name: &str, File: &str, Input: &str) {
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
fn Match_Default_Form_And_Save_Path() {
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

/// Hit, miss and repair counters move as expected and every path, including a
/// repaired output, stays byte-identical to the uncached `Form` + `Save` path.
#[test]
fn Track_Hit_Miss_Repair_And_Parity_Counters() {
	let Root = Scratch("counters");

	let Context = Context_For(&Root);

	let At = Root.join("out/Out.rs");

	let Input = "fn f() { let X = 5; g(X); }\n";

	let Expected = super::super::Form::Fn(&At, Input, "Test").expect("form");

	assert!(Write_At(&Context, &At, Input, "Test").expect("miss"));

	assert_eq!(std::fs::read_to_string(&At).expect("read"), Expected);

	let Stats = Context.Counters.Snapshot();

	assert_eq!(
		(Stats.Hits, Stats.Misses, Stats.Repairs, Stats.Pruned),
		(0, 1, 0, 0)
	);

	assert!(!Write_At(&Context, &At, Input, "Test").expect("hit"));

	let Stats = Context.Counters.Snapshot();

	assert_eq!(
		(Stats.Hits, Stats.Misses, Stats.Repairs, Stats.Pruned),
		(1, 1, 0, 0)
	);

	// A tampered output is a miss that repairs and restores exact bytes.
	std::fs::write(&At, "tampered").expect("tamper");

	assert!(Write_At(&Context, &At, Input, "Test").expect("repair"));

	assert_eq!(std::fs::read_to_string(&At).expect("read"), Expected);

	let Stats = Context.Counters.Snapshot();

	assert_eq!(
		(Stats.Hits, Stats.Misses, Stats.Repairs, Stats.Pruned),
		(1, 2, 1, 0)
	);

	// A missing output is repaired the same way.
	std::fs::remove_file(&At).expect("remove");

	assert!(Write_At(&Context, &At, Input, "Test").expect("restore"));

	assert_eq!(std::fs::read_to_string(&At).expect("read"), Expected);

	let Stats = Context.Counters.Snapshot();

	assert_eq!(
		(Stats.Hits, Stats.Misses, Stats.Repairs, Stats.Pruned),
		(1, 3, 2, 0)
	);

	// A changed input is a plain miss, not a repair, and its bytes still match
	// the default path.
	let Other = "fn f() { let X = 6; g(X); }\n";

	assert!(Write_At(&Context, &At, Other, "Test").expect("changed"));

	let Stats = Context.Counters.Snapshot();

	assert_eq!(
		(Stats.Hits, Stats.Misses, Stats.Repairs, Stats.Pruned),
		(1, 4, 2, 0)
	);

	let Default = Root.join("default/Out.rs");

	std::fs::create_dir_all(Default.parent().expect("parent")).expect("dir");

	let Expected_Other =
		super::super::Form::Fn(&Default, Other, "Test").expect("form");

	super::super::Save::Fn(&Default, &Expected_Other).expect("save");

	assert_eq!(
		std::fs::read(&At).expect("cached"),
		std::fs::read(&Default).expect("default")
	);

	let _ = std::fs::remove_dir_all(&Root);
}

/// A hit refreshes the row's last-used timestamp, so the entry cap evicts the
/// least recently used row, never deletes its output file, and the evicted
/// path simply misses and re-emits identical bytes.
#[test]
fn Evict_By_Entries_And_Keep_Recently_Used() {
	let Root = Scratch("evict-entries");

	let Context = Context_With(
		&Root,
		Limits {
			Max_Entries: 2,
			Max_Age: None,
			Max_Bytes: None,
			Refresh: std::time::Duration::ZERO,
			..Limits::default()
		},
	);

	let A = Emit(&Context, &Root, "A.json", "{\"A\":1}\n");

	let B = Emit(&Context, &Root, "B.json", "{\"B\":2}\n");

	assert_eq!(Read(&Context.Dir).len(), 2);

	assert_eq!(Context.Counters.Snapshot().Pruned, 0);

	// Make A the oldest row, then touch it with a hit: it becomes most recent.
	Set_Used(&Context, "out/A.json", 10);

	Set_Used(&Context, "out/B.json", 20);

	assert!(!Write_At(&Context, &A, "{\"A\":1}\n", "Test").expect("hit"));

	assert!(Row(&Context, "out/A.json").Used > 20);

	// C pushes the cache over two rows; B is now the oldest and is evicted.
	let C = Emit(&Context, &Root, "C.json", "{\"C\":3}\n");

	let Entries = Read(&Context.Dir);

	assert_eq!(Entries.len(), 2);

	assert!(Entries.contains_key("out/A.json"));

	assert!(Entries.contains_key("out/C.json"));

	assert!(!Entries.contains_key("out/B.json"));

	let Stats = Context.Counters.Snapshot();

	assert_eq!(
		(Stats.Hits, Stats.Misses, Stats.Evicted, Stats.Pruned),
		(1, 3, 1, 1)
	);

	// Eviction never deletes an emitted output file.
	assert!(B.exists());

	assert_eq!(std::fs::read_to_string(&B).expect("B"), "{\"B\":2}\n");

	// The evicted path's next emit misses, recomputes identical bytes (reported
	// unchanged) and gets a fresh row while another oldest row makes room.
	assert!(!Write_At(&Context, &B, "{\"B\":2}\n", "Test").expect("re-emit"));

	assert_eq!(std::fs::read_to_string(&B).expect("B"), "{\"B\":2}\n");

	let Entries = Read(&Context.Dir);

	assert!(Entries.contains_key("out/B.json"));

	assert_eq!(Entries.len(), 2, "collection stays at two rows");

	assert!(C.exists());

	let _ = std::fs::remove_dir_all(&Root);
}

/// The byte cap sums referenced output sizes, evicts oldest-used rows first and
/// always keeps the row just recorded even when it alone exceeds the cap.
#[test]
fn Evict_By_Bytes_Keeping_Newest_And_Outputs() {
	let Root = Scratch("evict-bytes");

	let Context = Context_With(
		&Root,
		Limits {
			Max_Entries: 0,
			Max_Age: None,
			Max_Bytes: Some(25),
			Refresh: std::time::Duration::ZERO,
			..Limits::default()
		},
	);

	let A = Emit(&Context, &Root, "A.json", "aaaaaaaaaa\n");

	let B = Emit(&Context, &Root, "B.json", "bbbbbbbbbb\n");

	assert_eq!(std::fs::metadata(&A).expect("A").len(), 11);

	assert_eq!(std::fs::metadata(&B).expect("B").len(), 11);

	assert_eq!(Read(&Context.Dir).len(), 2);

	Set_Used(&Context, "out/A.json", 10);

	Set_Used(&Context, "out/B.json", 20);

	// 33 bytes > 25: the oldest (A) goes first and 22 bytes fits.
	let C = Emit(&Context, &Root, "C.json", "cccccccccc\n");

	let Entries = Read(&Context.Dir);

	assert_eq!(Entries.len(), 2);

	assert!(Entries.contains_key("out/B.json"));

	assert!(Entries.contains_key("out/C.json"));

	assert_eq!(Context.Counters.Snapshot().Evicted, 1);

	assert!(A.exists() && B.exists() && C.exists());

	// A single output over the cap is still kept as the newest row; every other
	// row is evicted and no output file is touched.
	let Big = Emit(&Context, &Root, "Big.json", &"x".repeat(100));

	let Entries = Read(&Context.Dir);

	assert_eq!(Entries.len(), 1);

	assert!(Entries.contains_key("out/Big.json"));

	assert_eq!(std::fs::read_to_string(&Big).expect("Big").len(), 100);

	assert!(A.exists() && B.exists() && C.exists());

	let Stats = Context.Counters.Snapshot();

	assert_eq!((Stats.Misses, Stats.Evicted, Stats.Pruned), (4, 3, 3));

	let _ = std::fs::remove_dir_all(&Root);
}

/// Rows older than the age cap are evicted while recently used rows stay, and
/// a retired TSV manifest is inert and never read.
#[test]
fn Evict_By_Age_And_Prune_Legacy_Rows() {
	let Root = Scratch("evict-age");

	let Context = Context_With(
		&Root,
		Limits {
			Max_Entries: 0,
			Max_Age: Some(std::time::Duration::from_secs(60)),
			Max_Bytes: None,
			Refresh: std::time::Duration::ZERO,
			..Limits::default()
		},
	);

	let Now = Hosted::Time::Now_Millis::Fn();

	let A = Emit(&Context, &Root, "A.json", "{\"A\":1}\n");

	let _B = Emit(&Context, &Root, "B.json", "{\"B\":2}\n");

	Set_Used(&Context, "out/A.json", Now.saturating_sub(3_600_000));

	Set_Used(&Context, "out/B.json", Now.saturating_sub(10_000));

	// Writing C triggers collection: A is older than 60 s and goes; B stays.
	let _C = Emit(&Context, &Root, "C.json", "{\"C\":3}\n");

	let Entries = Read(&Context.Dir);

	assert!(!Entries.contains_key("out/A.json"));

	assert!(Entries.contains_key("out/B.json"));

	assert!(Entries.contains_key("out/C.json"));

	assert!(A.exists(), "aged row eviction keeps the output file");

	assert_eq!(Context.Counters.Snapshot().Evicted, 1);

	// The retired TSV manifest is inert: its rows are never read as entries.
	let Legacy = format!(
		"# land-emit-cache manifest v2\n{}\t{}\tout/Legacy.json\t0\n",
		Digest_Of('a'),
		Digest_Of('b')
	);

	std::fs::write(Context.Dir.join("manifest.tsv"), Legacy)
		.expect("retired manifest");

	assert!(!Read(&Context.Dir).contains_key("out/Legacy.json"));

	let _D = Emit(&Context, &Root, "D.json", "{\"D\":4}\n");

	let Entries = Read(&Context.Dir);

	assert!(!Entries.contains_key("out/Legacy.json"));

	assert!(Entries.contains_key("out/D.json"));

	assert!(Entries.contains_key("out/B.json"));

	assert!(Entries.contains_key("out/C.json"));

	assert_eq!(Entries.len(), 3);

	let _ = std::fs::remove_dir_all(&Root);
}

/// Collection removes only stale manifest temp files: fresh temps are kept for
/// their grace period and foreign files in the cache directory are untouched.
#[test]
fn Prune_Stale_Temps_And_Leave_Foreign_Files() {
	let Root = Scratch("temps");

	let Context = Context_With(&Root, Uncapped());

	std::fs::create_dir_all(&Context.Dir).expect("cache dir");

	let Stale = Context.Dir.join(format!("{TEMP_PREFIX}999-1"));

	let Fresh = Context.Dir.join(format!("{TEMP_PREFIX}999-2"));

	let Foreign = Context.Dir.join("orphan.bin");

	let Kept = Context.Dir.join("keep.txt");

	std::fs::write(&Stale, "stale").expect("stale");

	std::fs::write(&Fresh, "fresh").expect("fresh");

	std::fs::write(&Foreign, "foreign").expect("foreign");

	std::fs::write(&Kept, "keep").expect("keep");

	Age_File(&Stale, 3600);

	let _ = Emit(&Context, &Root, "A.json", "{\"A\":1}\n");

	assert!(!Stale.exists(), "stale temp pruned");

	assert!(Fresh.exists(), "fresh temp kept during its grace period");

	assert!(Foreign.exists(), "unknown cache-dir files are never deleted");

	assert!(Kept.exists());

	let Stats = Context.Counters.Snapshot();

	assert_eq!((Stats.Temps, Stats.Evicted, Stats.Pruned), (1, 0, 1));

	Age_File(&Fresh, 3600);

	let _ = Emit(&Context, &Root, "B.json", "{\"B\":2}\n");

	assert!(!Fresh.exists(), "temp older than the grace period is pruned");

	let Stats = Context.Counters.Snapshot();

	assert_eq!((Stats.Temps, Stats.Pruned), (2, 2));

	// Our own writes leave no lock or manifest temp behind.
	let Leftovers: Vec<String> = std::fs::read_dir(&Context.Dir)
		.expect("dir")
		.flatten()
		.map(|Each| Each.file_name().to_string_lossy().into_owned())
		.filter(|Name| Name.contains("tmp") || Name.contains("lock"))
		.collect();

	assert!(Leftovers.is_empty(), "leftovers: {Leftovers:?}");

	let _ = std::fs::remove_dir_all(&Root);
}

/// A fresh lock held by another build never blocks the atomic record or the
/// output write; a stale lock is stolen by collection and removed.
#[test]
fn Skip_Recording_On_Lock_Contention_And_Steal_Stale_Lock() {
	let Root = Scratch("lock");

	let Context = Context_With(
		&Root,
		Limits {
			Lock_Wait: std::time::Duration::from_millis(40),
			Lock_Stale: std::time::Duration::from_secs(300),
			Refresh: std::time::Duration::ZERO,
			..Uncapped()
		},
	);

	std::fs::create_dir_all(&Context.Dir).expect("cache dir");

	let Lock_Path = Context.Dir.join(Hosted::Cache::Manager::Lock_File);

	std::fs::write(&Lock_Path, "other\t1\n").expect("lock");

	let At = Root.join("out/Out.json");

	assert!(
		Write_At(&Context, &At, "{\"A\":1}\n", "Test")
			.expect("emit under contention")
	);

	assert_eq!(std::fs::read_to_string(&At).expect("read"), "{\"A\":1}\n");

	assert!(
		Read(&Context.Dir).contains_key("out/Out.json"),
		"atomic record never waits on the collection lock"
	);

	assert_eq!(
		std::fs::read_to_string(&Lock_Path).expect("lock"),
		"other\t1\n",
		"the other owner's lock is left alone"
	);

	let Stats = Context.Counters.Snapshot();

	assert_eq!((Stats.Misses, Stats.Pruned), (1, 0));

	// A lock older than the stale threshold is stolen by collection.
	Age_File(&Lock_Path, 600);

	let Other = Root.join("out/Other.json");

	assert!(
		Write_At(&Context, &Other, "{\"A\":2}\n", "Test")
			.expect("emit after stale lock")
	);

	assert!(Read(&Context.Dir).contains_key("out/Other.json"));

	assert!(!Lock_Path.exists(), "stolen lock removed on drop");

	assert!(!Write_At(&Context, &Other, "{\"A\":2}\n", "Test").expect("hit"));

	let Stats = Context.Counters.Snapshot();

	assert_eq!((Stats.Hits, Stats.Misses), (1, 2));

	let _ = std::fs::remove_dir_all(&Root);
}

/// Concurrent emits under entry eviction never lose or corrupt an output; the
/// manifest stays bounded, well formed and free of temp/lock leftovers.
#[test]
fn Keep_Concurrent_Emits_Consistent_Under_Eviction() {
	let Root = Scratch("concurrent");

	let Context = Context_With(
		&Root,
		Limits {
			Max_Entries: 2,
			Max_Age: None,
			Max_Bytes: None,
			Lock_Wait: std::time::Duration::from_secs(5),
			Refresh: std::time::Duration::ZERO,
			..Limits::default()
		},
	);

	let Workers = 4usize;

	let Rounds = 8usize;

	let Handles: Vec<_> = (0..Workers)
		.map(|Worker| {
			let Worker_Context = Context.clone();

			let Worker_Root = Root.clone();

			std::thread::spawn(move || {
				for Round in 0..Rounds {
					let Name = format!("W{Worker}.json");

					let Input = format!("{{\"W\":{Worker},\"R\":{Round}}}\n");

					let At = Worker_Root.join("out").join(&Name);

					Write_At(&Worker_Context, &At, &Input, "Test")
						.expect("concurrent emit");

					assert_eq!(
						std::fs::read_to_string(&At).expect("read"),
						Input
					);
				}
			})
		})
		.collect();

	for Handle in Handles {
		Handle.join().expect("worker");
	}

	for Worker in 0..Workers {
		let Expected = format!("{{\"W\":{Worker},\"R\":{}}}\n", Rounds - 1);

		assert_eq!(
			std::fs::read_to_string(Root.join(&format!("out/W{Worker}.json")))
				.expect("final"),
			Expected,
			"every worker's final output is intact"
		);
	}

	let Entries = Read(&Context.Dir);

	assert!(Entries.len() <= 2, "bounded entries: {}", Entries.len());

	assert!(!Entries.is_empty());

	for Path in Entries.keys() {
		assert!(Root.join(Path).exists(), "row points at existing output");
	}

	let Names: Vec<String> = std::fs::read_dir(&Context.Dir)
		.expect("dir")
		.flatten()
		.map(|Each| Each.file_name().to_string_lossy().into_owned())
		.collect();

	assert!(
		!Names.iter().any(|Name| Name.contains("tmp") || Name.contains("lock")),
		"leftovers: {Names:?}"
	);

	let Stats = Context.Counters.Snapshot();

	assert_eq!(Stats.Hits + Stats.Misses, (Workers * Rounds) as u64);

	assert_eq!(Stats.Pruned, Stats.Evicted + Stats.Temps);

	assert!(Stats.Evicted > 0, "eviction ran under contention");

	let _ = std::fs::remove_dir_all(&Root);
}

/// A corrupt manager entry is a plain miss, never a repair, and the commit
/// rewrites a valid entry.
#[test]
fn Treat_Corrupt_Manifest_As_Miss_And_Rewrite() {
	let Root = Scratch("corrupt-counters");

	let Context = Context_For(&Root);

	let At = Root.join("out/Out.json");

	std::fs::create_dir_all(&Context.Dir).expect("cache dir");

	let Input = "{\"A\":1}\n";

	let Key = Key_Of(&At, Input, "Test", &Context).expect("key");

	let Manager_Key = Manager_Key(&Key).expect("manager key");

	let Entry_Path = Context.Dir.join(Manager_Key.Relative_Path());

	std::fs::create_dir_all(Entry_Path.parent().expect("entry parent"))
		.expect("entry parent");

	std::fs::write(&Entry_Path, b"not an entry\n").expect("corrupt entry");

	std::fs::write(Context.Dir.join("manifest.tsv"), "not a manifest\n")
		.expect("retired manifest");

	assert!(Write_At(&Context, &At, Input, "Test").expect("emit"));

	assert_eq!(std::fs::read_to_string(&At).expect("read"), "{\"A\":1}\n");

	let Stats = Context.Counters.Snapshot();

	assert_eq!(
		(Stats.Hits, Stats.Misses, Stats.Repairs, Stats.Pruned),
		(0, 1, 0, 0)
	);

	assert!(Read(&Context.Dir).contains_key("out/Out.json"));

	assert!(!Write_At(&Context, &At, Input, "Test").expect("hit"));

	assert_eq!(Context.Counters.Snapshot().Hits, 1);

	let _ = std::fs::remove_dir_all(&Root);
}

/// The caller variant is part of the key, so checked and unchecked emits never
/// share a record.
#[test]
fn Separate_Checked_And_Unchecked_Keys_By_Variant() {
	let Root = Scratch("variant-key");

	let Context = Context_For(&Root);

	let At = Root.join("out/Out.json");

	let Input = "{\"A\":1}\n";

	let Unchecked =
		Key_Of(&At, Input, "Test", &Context).expect("unchecked key");

	let Checked = Key_Of_Variant(&At, Input, "Test", "checked/1", &Context)
		.expect("checked key");

	let Other = Key_Of_Variant(&At, Input, "Test", "checked/2", &Context)
		.expect("other key");

	assert_ne!(Checked.Input, Unchecked.Input);

	assert_ne!(Checked.Input, Other.Input);

	assert_eq!(
		Checked.Input,
		Key_Of_Variant(&At, Input, "Test", "checked/1", &Context)
			.expect("same key")
			.Input
	);
}

/// A checked caller records its final digest through `Commit` and then hits;
/// another variant and another input both miss.
#[test]
fn Record_And_Hit_Through_Variant_Begin_Commit() {
	let Root = Scratch("variant-decide");

	let Context = Context_For(&Root);

	let At = Root.join("out/Out.json");

	let Input = "{\"A\":1}\n";

	let Plan =
		Begin_At_Variant(&Context, &At, Input, "Test", "checked/1", true)
			.expect("plan");

	assert!(!Plan.Hit, "a cold emit is a miss");

	let Final = super::super::Form::Fn(&At, Input, "Test").expect("form");

	std::fs::write(&At, &Final).expect("write output");

	Commit(&Plan, &Final);

	assert!(
		Begin_At_Variant(&Context, &At, Input, "Test", "checked/1", true)
			.expect("plan")
			.Hit,
		"the same input and existing output digest hit"
	);

	assert!(
		!Begin_At_Variant(&Context, &At, Input, "Test", "checked/2", true)
			.expect("plan")
			.Hit,
		"another variant misses"
	);

	assert!(
		!Begin_At_Variant(
			&Context,
			&At,
			"{\"A\":2}\n",
			"Test",
			"checked/1",
			true
		)
		.expect("plan")
		.Hit,
		"another input misses"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

/// A read-only hit never refreshes the entry timestamp; a write-path hit does.
#[test]
fn Keep_Timestamp_On_Read_Only_Hit() {
	let Root = Scratch("variant-refresh");

	let Context = Context_With(&Root, Uncapped());

	let At = Root.join("out/Out.json");

	let Input = "{\"A\":1}\n";

	let Plan =
		Begin_At_Variant(&Context, &At, Input, "Test", "checked/1", true)
			.expect("plan");

	let Final = super::super::Form::Fn(&At, Input, "Test").expect("form");

	std::fs::write(&At, &Final).expect("write output");

	Commit(&Plan, &Final);

	Set_Used(&Context, "out/Out.json", 0);

	assert!(
		Begin_At_Variant(&Context, &At, Input, "Test", "checked/1", false)
			.expect("plan")
			.Hit
	);

	assert_eq!(
		Row(&Context, "out/Out.json").Used,
		0,
		"a read-only hit leaves the entry timestamp untouched"
	);

	assert!(
		Begin_At_Variant(&Context, &At, Input, "Test", "checked/1", true)
			.expect("plan")
			.Hit
	);

	assert!(
		Row(&Context, "out/Out.json").Used > 0,
		"a write-path hit refreshes the entry timestamp"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

/// Absent source trees contribute no material, so a workspace without them
/// still keys emits instead of making every emit uncacheable.
#[test]
fn Contribute_Empty_Material_For_Absent_Source_Trees() {
	let Root = Scratch("absent-trees");

	assert_eq!(Source_Fingerprint(&Root).expect("absent trees succeed"), "");

	let Context = Context_For(&Root);

	let At = Root.join("out/Out.json");

	assert!(
		Key_Of(&At, "{\"A\":1}\n", "Test", &Context).is_some(),
		"an absent tree must not make the emit unkeyable"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

/// Present source trees are digested deterministically while absent sibling
/// trees stay empty, so fully present trees keep a stable key.
#[test]
fn Digest_Present_Source_Trees_And_Keep_Absent_Siblings_Empty() {
	let Root = Scratch("present-trees");

	let Source = Root
		.join("Substrate")
		.join("Eliminate")
		.join("Source")
		.join("Stage")
		.join("Example.rs");

	std::fs::create_dir_all(Source.parent().expect("parent"))
		.expect("source tree");

	std::fs::write(&Source, "pub fn Example() {}\n").expect("write source");

	let First = Source_Fingerprint(&Root).expect("present tree");

	assert_eq!(First.len(), 64);

	assert_eq!(
		Source_Fingerprint(&Root).expect("repeat"),
		First,
		"an unchanged tree keeps its digest"
	);

	std::fs::write(&Source, "pub fn Example() -> usize { 1 }\n")
		.expect("edit source");

	assert_ne!(
		Source_Fingerprint(&Root).expect("edited tree"),
		First,
		"an edited source file changes the digest"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

/// A present source path that is not a directory cannot be collected, so the
/// fingerprint errors instead of keying on a partial tree.
#[test]
fn Refuse_Non_Directory_Source_Tree() {
	let Root = Scratch("blocked-tree");

	std::fs::create_dir_all(Root.join("Substrate").join("Eliminate"))
		.expect("tree parent");

	std::fs::write(
		Root.join("Substrate").join("Eliminate").join("Source"),
		"not a directory",
	)
	.expect("blocked source tree");

	let Error = Source_Fingerprint(&Root)
		.expect_err("present non-directory tree must error");

	assert!(
		Error.contains("Eliminate"),
		"error names the blocked tree: {Error}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

/// Contract law rows: bounded cache capacity, decision additivity and closed
/// status family.
#[test]
fn Emit_Held_Law_Rows_For_Cache_Capacity_And_Counter_Additivity() {
	let Root = Scratch("contract-laws");

	let Context = Context_With(&Root, Limits { Max_Entries: 2, ..Uncapped() });

	for Index in 0..4 {
		let _ = Emit(
			&Context,
			&Root,
			&format!("out/{Index}.json"),
			&format!("{{\"Index\":{Index}}}"),
		);
	}

	let Snapshot = Context.Counters.Snapshot().expect("snapshot");

	let mut Rows = Carrier::Contract_Law_Rows();

	Rows.push(Carrier::Verify_Bounded_Capacity(
		Read(&Context.Dir).len(),
		Context.Limits.Max_Entries,
		"cache retains at most its entry cap",
	));

	Rows.push(Carrier::Verify_Measurement_Additivity(
		Snapshot.Hits + Snapshot.Misses + Snapshot.Repairs,
		4u64,
		"cache decisions sum to emits",
	));

	assert!(Carrier::Assert_Held_Laws(&Rows).Validate().is_ok());
}
