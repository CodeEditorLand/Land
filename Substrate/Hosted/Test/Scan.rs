//! # Hosted::Test::Scan: shared incremental scanner cache correctness
//!
//! ## Contract
//!
//! - `Scan::File::Digest` equals `Hosted::Digest::Bytes` over the raw bytes and
//!   `Hosted::Digest::File`, and its text/parsed caches invalidate on change; a
//!   large multi-chunk file and an empty file digest through the streaming
//!   `Hosted::Digest::Stream::Read` path with the same digest and byte length.
//! - `Scan::Tree::Directory` equals the canonical sorted manifest digest and
//!   `Hosted::Digest::Tree::Directory`; an unchanged tree returns the same
//!   digest, a changed file changes it, a removed file changes it, and a cold
//!   cache recomputes the same digest.
//! - `Scan::Files` applies extension, suffix, skip-directory and skip-file
//!   filters in deterministic sorted order.
//!
//! ## Limits
//!
//! - Temporary trees under the system temp directory; symlink, permission and
//!   non-UTF-8 name edge cases are not covered.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

mod Support;

static TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn Lock() -> std::sync::MutexGuard<'static, ()> {

	let Guard = TEST_LOCK.lock().unwrap_or_else(|Each| Each.into_inner());

	Scan::Cache::Unbind();

	Scan::Cache::Clear();

	Scan::Metrics::Reset();

	Guard
}

#[test]
fn DigestTextAndParsedReuseStampCache() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanDigest");

	Scan::Cache::Bind(&Root);

	let File = Root.join("alpha.txt");

	std::fs::write(&File, "alpha").unwrap();

	let (SHA, Bytes) = Scan::File::Digest(&File).expect("digest");

	assert_eq!(SHA, Digest::Bytes::Fn(b"alpha"));

	assert_eq!(Bytes, 5);

	assert_eq!(Digest::File::Fn(&File).expect("digest file"), SHA);

	let Text = Scan::File::Text(&File).expect("text");

	assert_eq!(&*Text, "alpha");

	let Parsed =
		Scan::File::Parsed::<usize>("scan-test-length", &File, |Each| {
			Each.len()
		})
		.expect("parsed");

	assert_eq!(*Parsed, 5);

	// A cached parse is returned without re-running the parser.
	let Cached = Scan::File::Parsed::<usize>("scan-test-length", &File, |_| {
		panic!("unchanged parsed metadata must come from the cache")
	})
	.expect("cached parsed");

	assert_eq!(*Cached, 5);

	let Before = Scan::Metrics::Snapshot();

	let _ = Scan::File::Digest(&File).expect("cached digest");

	let _ = Scan::File::Text(&File).expect("cached text");

	let _ = Scan::File::Parsed::<usize>("scan-test-length", &File, |_| {
		panic!("cached parsed")
	})
	.expect("cached parsed");

	let After = Scan::Metrics::Snapshot();

	assert!(After.File_Hits > Before.File_Hits);

	assert!(After.Text_Hits > Before.Text_Hits);

	assert!(After.Parsed_Hits > Before.Parsed_Hits);

	// A changed file invalidates digest, text and parsed metadata.
	std::fs::write(&File, "beta!!").unwrap();

	let (Changed, Changed_Bytes) =
		Scan::File::Digest(&File).expect("changed digest");

	assert_eq!(Changed, Digest::Bytes::Fn(b"beta!!"));

	assert_eq!(Changed_Bytes, 6);

	assert_ne!(Changed, SHA);

	assert_eq!(&*Scan::File::Text(&File).expect("changed text"), "beta!!");

	let Reparsed =
		Scan::File::Parsed::<usize>("scan-test-length", &File, |Each| {
			Each.len()
		})
		.expect("reparsed");

	assert_eq!(*Reparsed, 6);

	// A removed file is never served from the cache.
	std::fs::remove_file(&File).unwrap();

	assert!(Scan::File::Digest(&File).is_err());

	assert!(Scan::File::Text(&File).is_err());

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn DirectoryDigestTracksChangedAndRemovedFiles() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanTree");

	Scan::Cache::Bind(&Root);

	let Dir = Root.join("tree");

	std::fs::create_dir_all(Dir.join("Sub")).unwrap();

	std::fs::write(Dir.join("A.txt"), "one").unwrap();

	std::fs::write(Dir.join("Sub").join("B.rs"), "two").unwrap();

	let Expected = |Rows: &[(&str, &str)]| -> (String, u64, Vec<u8>) {
		let mut Sorted = Rows.to_vec();

		Sorted.sort_by(|Left, Right| Left.0.cmp(Right.0));

		let mut Manifest: Vec<u8> = Vec::new();

		let mut Total = 0u64;

		for (Relative, Content) in Sorted {
			Manifest.extend_from_slice(Relative.as_bytes());

			Manifest.push(0);

			Manifest.extend_from_slice(
				Digest::Bytes::Fn(Content.as_bytes()).as_bytes(),
			);

			Manifest.push(b'\n');

			Total += Content.len() as u64;
		}

		(Digest::Bytes::Fn(&Manifest), Total, Manifest)
	};

	let (First, First_Bytes) = Scan::Tree::Directory(&Dir).expect("directory");

	let (Expected_SHA, Expected_Bytes, Expected_Manifest) =
		Expected(&[("A.txt", "one"), ("Sub/B.rs", "two")]);

	assert_eq!(First, Expected_SHA);

	assert_eq!(First_Bytes, Expected_Bytes);

	assert_eq!(
		Scan::Tree::Manifest(&Dir).expect("manifest"),

		Expected_Manifest
	);

	assert_eq!(
		Digest::Tree::Directory(&Dir).expect("tree facade"),

		(Expected_SHA.clone(), Expected_Bytes)
	);

	// The unchanged tree reuses the cached directory record.
	assert_eq!(
		Scan::Tree::Directory(&Dir).expect("cached directory"),

		(Expected_SHA.clone(), Expected_Bytes)
	);

	// Dropping the process cache still reuses the persisted directory record
	// keyed by the directory fingerprint.
	let Before_Persistent = Scan::Metrics::Snapshot().Directory_Persisted_Hits;

	Scan::Cache::Clear();

	assert_eq!(
		Scan::Tree::Directory(&Dir).expect("persisted directory"),

		(Expected_SHA.clone(), Expected_Bytes)
	);

	assert!(
		Scan::Metrics::Snapshot().Directory_Persisted_Hits > Before_Persistent
	);

	// Changing one file changes only its row and the directory digest.
	std::fs::write(Dir.join("A.txt"), "one-plus").unwrap();

	let (Changed, _) = Scan::Tree::Directory(&Dir).expect("changed directory");

	let (Changed_Expected, _, Changed_Manifest) =
		Expected(&[("A.txt", "one-plus"), ("Sub/B.rs", "two")]);

	assert_eq!(Changed, Changed_Expected);

	assert_ne!(Changed, Expected_SHA);

	assert_eq!(
		Scan::Tree::Manifest(&Dir).expect("changed manifest"),

		Changed_Manifest
	);

	// Removing a file removes its row and changes the directory digest.
	std::fs::remove_file(Dir.join("Sub").join("B.rs")).unwrap();

	let (Removed, Removed_Bytes) =
		Scan::Tree::Directory(&Dir).expect("removed directory");

	let (Removed_Expected, Removed_Expected_Bytes, Removed_Manifest) =
		Expected(&[("A.txt", "one-plus")]);

	assert_eq!(Removed, Removed_Expected);

	assert_eq!(Removed_Bytes, Removed_Expected_Bytes);

	assert_eq!(
		Digest::Tree::Parse_Manifest(&Removed_Manifest)
			.expect("parse manifest"),

		vec![(String::from("A.txt"), Digest::Bytes::Fn(b"one-plus"))]
	);

	// A cold cache recomputes the identical digest.
	Scan::Cache::Clear();

	assert_eq!(
		Scan::Tree::Directory(&Dir).expect("cold directory"),

		(Removed_Expected.clone(), Removed_Expected_Bytes)
	);

	let _ = Scan::File::Digest(&Dir.join("A.txt")).expect("file digest");

	let (Files, Directories, _) = Scan::Cache::Counts();

	assert!(Files >= 1);

	assert!(Directories >= 1);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn FilesFiltersAndSortsThroughSharedWalker() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanFiles");

	std::fs::create_dir_all(Root.join("Sub")).unwrap();

	std::fs::create_dir_all(Root.join("Test")).unwrap();

	std::fs::write(Root.join("A.ts"), "a").unwrap();

	std::fs::write(Root.join("B.rs"), "b").unwrap();

	std::fs::write(Root.join("Test").join("C.ts"), "c").unwrap();

	std::fs::write(Root.join("Sub").join("D.rs"), "d").unwrap();

	std::fs::write(Root.join("Sub").join("E.test.ts"), "e").unwrap();

	std::fs::create_dir_all(Root.join("Temp")).unwrap();

	std::fs::write(Root.join("Small.txt"), "abc").unwrap();

	std::fs::write(Root.join("Large.txt"), "abcdef").unwrap();

	std::fs::write(Root.join("Temp").join("C.txt"), "x").unwrap();

	let Rust = Scan::Files::Try(
		&Root,

		&Scan::Options::ScanOptionsRow {
			Extensions: &["rs"],
			Skip_Directories: &["Test"],
			Follow_Links: true,
			Refuse_Errors: true,
			..Scan::Options::ScanOptionsRow::default()
		},
	)
	.expect("rust scan");

	assert_eq!(Rust, vec![Root.join("B.rs"), Root.join("Sub").join("D.rs")]);

	let TypeScript = Scan::Files::Fn(
		&Root,

		&Scan::Options::ScanOptionsRow {
			Extensions: &["ts"],
			Suffixes: &[".ts"],
			Skip_Directories: &["Test"],
			Skip_File: Some(&|Name| Name.contains(".test.")),
			Follow_Links: true,
			..Scan::Options::ScanOptionsRow::default()
		},
	);

	assert_eq!(TypeScript, vec![Root.join("A.ts")]);

	let Bounded = Scan::Files::Fn(
		&Root,

		&Scan::Options::ScanOptionsRow {
			Extensions: &["txt"],
			Max_Bytes: Some(3),
			Skip_Directory_Prefix: &["Temp"],
			Follow_Links: true,
			..Scan::Options::ScanOptionsRow::default()
		},
	);

	assert_eq!(Bounded, vec![Root.join("Small.txt")]);

	std::fs::create_dir_all(Root.join("Skipped")).unwrap();

	std::fs::write(Root.join("Skipped").join("X.txt"), "x").unwrap();

	let Excluded = vec![String::from("Skipped")];

	let Filtered = Scan::Files::Fn(
		&Root,

		&Scan::Options::ScanOptionsRow {
			Extensions: &["txt"],
			Max_Bytes: Some(3),
			Skip_Directory_Prefix: &["Temp"],
			Excluded: Excluded.as_slice(),
			Root: Some(Root.as_path()),
			Follow_Links: true,
			..Scan::Options::ScanOptionsRow::default()
		},
	);

	assert_eq!(Filtered, vec![Root.join("Small.txt")]);

	// Exclusions apply only when both Excluded and Root are present.
	let Unrooted = Scan::Files::Fn(
		&Root,

		&Scan::Options::ScanOptionsRow {
			Extensions: &["txt"],
			Max_Bytes: Some(3),
			Skip_Directory_Prefix: &["Temp"],
			Excluded: &Excluded,
			Root: None,
			Follow_Links: true,
			..Scan::Options::ScanOptionsRow::default()
		},
	);

	assert_eq!(
		Unrooted,

		vec![Root.join("Skipped").join("X.txt"), Root.join("Small.txt")]
	);

	std::fs::write(Root.join("Zero.txt"), b"").unwrap();

	let Zero = Scan::Files::Fn(
		&Root,

		&Scan::Options::ScanOptionsRow {
			Extensions: &["txt"],
			Max_Bytes: Some(0),
			Skip_Directory_Prefix: &["Temp"],
			Follow_Links: true,
			..Scan::Options::ScanOptionsRow::default()
		},
	);

	assert_eq!(Zero, vec![Root.join("Zero.txt")]);

	let All = Scan::Files::Fn(&Root, &Scan::Options::ScanOptionsRow::Empty());

	assert!(All.contains(&Root.join("A.ts")));

	assert!(All.contains(&Root.join("Skipped").join("X.txt")));

	assert!(All.contains(&Root.join("Temp").join("C.txt")));

	assert!(All.contains(&Root.join("Zero.txt")));

	assert!(
		Scan::Files::Fn(
			&Root.join("missing"),

			&Scan::Options::ScanOptionsRow::default()
		)
		.is_empty()
	);

	let Err(Missing_Error) = Scan::Files::Try(
		&Root.join("missing"),

		&Scan::Options::ScanOptionsRow {
			Refuse_Errors: true,
			..Scan::Options::ScanOptionsRow::default()
		},
	) else {
		panic!("missing root must fail");
	};

	assert!(Missing_Error.contains("missing"));

	let Err(File_Error) = Scan::Files::Try(
		&Root.join("A.ts"),

		&Scan::Options::ScanOptionsRow {
			Refuse_Errors: true,
			..Scan::Options::ScanOptionsRow::default()
		},
	) else {
		panic!("file root must fail");
	};

	assert!(File_Error.contains("A.ts"));

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn ParsedMetadataPersistsAcrossProcessCacheClear() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanPersist");

	Scan::Cache::Bind(&Root);

	let File = Root.join("persist.txt");

	let Other = Root.join("other.txt");

	std::fs::write(&File, "alpha").unwrap();

	std::fs::write(&Other, "gamma").unwrap();

	let Other_First = Scan::File::Parsed::<usize>(
		"scan-test-persist-other",

		&Other,

		|Text| Text.len(),
	)
	.expect("other parse");

	assert_eq!(*Other_First, 5);

	let First =
		Scan::File::Parsed::<usize>("scan-test-persist", &File, |Text| {
			Text.len()
		})
		.expect("first parse");

	assert_eq!(*First, 5);

	// Simulate a new process: drop every process-local record, keep the bound
	// persistent shared cache.
	Scan::Cache::Clear();

	let Before = Scan::Metrics::Snapshot();

	let Cached =
		Scan::File::Parsed::<usize>("scan-test-persist", &File, |_| {
			panic!("persistent parsed metadata must be reused")
		})
		.expect("persistent parse");

	assert_eq!(*Cached, 5);

	let After = Scan::Metrics::Snapshot();

	assert!(After.Parsed_Persisted_Hits > Before.Parsed_Persisted_Hits);

	assert!(After.Parsed_Persisted_Misses >= Before.Parsed_Persisted_Misses);

	// A changed file makes only its own parsed row stale and re-runs Parse.
	std::fs::write(&File, "beta!!").unwrap();

	let Changed =
		Scan::File::Parsed::<usize>("scan-test-persist", &File, |Text| {
			Text.len()
		})
		.expect("changed parse");

	assert_eq!(*Changed, 6);

	assert!(Scan::Metrics::Snapshot().Parsed_Persisted_Misses > 0);

	// Another unchanged file keeps its own persisted parsed row.
	let Other_Cached =
		Scan::File::Parsed::<usize>("scan-test-persist-other", &Other, |_| {
			panic!("unaffected parsed metadata must be reused")
		})
		.expect("other persistent parse");

	assert_eq!(*Other_Cached, 5);

	assert!(Scan::Metrics::Snapshot().Parsed_Writes >= 2);

	// A removed file is never served from the parsed cache.
	std::fs::remove_file(&File).unwrap();

	assert!(
		Scan::File::Parsed::<usize>("scan-test-persist", &File, |Text| {
			Text.len()
		})
		.is_err()
	);

	assert!(!Scan::Metrics::Line().is_empty());

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CollectEvictsStaleEntriesHealsCorruptionAndInvalidatesCrossOwnerInputs() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanCollect");

	Scan::Cache::Bind(&Root);

	let Config = Root.join("Config");

	std::fs::create_dir_all(&Config).unwrap();

	let Registry = Config.join("Registry.rs");

	let Ownership = Config.join("Ownership.rs");

	let Topology = Config.join("WorkspaceTopology.rs");

	let Template = Config.join("Template.rs");

	let Profiles = Config.join("profiles.toml");

	for (Path, Text) in [
		(&Registry, "registry-v1"),

		(&Ownership, "ownership-v1"),

		(&Topology, "topology-v1"),

		(&Template, "template-v1"),

		(&Profiles, "profiles-v1"),
	] {
		std::fs::write(Path, Text).unwrap();

		let Parsed =
			Scan::File::Parsed::<String>("scan-test-config", Path, |Source| {
				Source.to_string()
			})
			.expect("config parse");

		assert_eq!(&*Parsed, Text);
	}

	let Tree = Root.join("Tree");

	std::fs::create_dir_all(&Tree).unwrap();

	std::fs::write(Tree.join("A.txt"), "one").unwrap();

	let (Original_Digest, _) =
		Scan::Tree::Directory(&Tree).expect("tree digest");

	// Cross-owner changes: Registry/Ownership/WorkspaceTopology/template/config
	// files are ordinary stamp-keyed inputs; a removed file and a changed tree
	// leave stale persistent rows behind until collection.
	std::fs::remove_file(&Registry).unwrap();

	std::fs::write(Tree.join("A.txt"), "two-plus").unwrap();

	let Report = Scan::Cache::Collect();

	assert!(Report.Bound);

	assert!(Report.File_Evicted >= 1);

	assert!(Report.Directory_Evicted >= 1);

	assert!(Report.Kept >= 4);

	assert!(Scan::Metrics::Snapshot().Gc_Runs >= 1);

	assert!(Scan::Metrics::Snapshot().Gc_Removed >= 2);

	// The kept parsed rows still serve persistent hits; the changed tree
	// recomputes a different directory digest.
	let Kept =
		Scan::File::Parsed::<String>("scan-test-config", &Ownership, |_| {
			panic!("kept parsed metadata must be reused")
		})
		.expect("kept parse");

	assert_eq!(&*Kept, "ownership-v1");

	let (Changed_Digest, _) =
		Scan::Tree::Directory(&Tree).expect("changed tree");

	assert_ne!(Changed_Digest, Original_Digest);

	// Explicit cross-owner invalidation drops the named path or subtree.
	let Templates = Root.join("Templates");

	std::fs::create_dir_all(&Templates).unwrap();

	let Model = Templates.join("Model.rs");

	std::fs::write(&Model, "template-model-v1").unwrap();

	let _ =
		Scan::File::Parsed::<String>("scan-test-config", &Model, |Source| {
			Source.to_string()
		})
		.expect("template parse");

	assert!(Scan::Cache::Invalidate_Prefix(&Templates) >= 1);

	let Reparsed =
		Scan::File::Parsed::<String>("scan-test-config", &Model, |Source| {
			format!("{Source}-reparsed")
		})
		.expect("reparsed template");

	assert_eq!(&*Reparsed, "template-model-v1-reparsed");

	assert!(Scan::Cache::Invalidate_Path(&Ownership) >= 1);

	let Invalidated =
		Scan::File::Parsed::<String>("scan-test-config", &Ownership, |_| {
			String::from("invalidated")
		})
		.expect("invalidated");

	assert_eq!(&*Invalidated, "invalidated");

	// Writer hook: Note_Write drops the written path and its parent directory
	// records so the next read re-parses instead of serving a stale row.
	assert!(Scan::Cache::Note_Write(&Root, &[Topology.clone()]) >= 1);

	let Rewritten =
		Scan::File::Parsed::<String>("scan-test-config", &Topology, |_| {
			String::from("rewritten")
		})
		.expect("note write");

	assert_eq!(&*Rewritten, "rewritten");

	// Corruption healing: corrupt every persisted scan entry; a read misses
	// and recomputes/writes the healed record, and collection removes the rest.
	let Cache_Root = Scan::Cache::Bound_Root().expect("bound cache root");

	let Entries: Vec<std::path::PathBuf> =
		Hosted::Walk::FilesAny::Fn(&Cache_Root, &[])
			.into_iter()
			.filter(|Path| {
				Path.extension().and_then(|Each| Each.to_str()) == Some("entry")
			})
			.collect();

	assert!(!Entries.is_empty());

	for Path in &Entries {
		std::fs::write(Path, b"corrupt-scan-cache-entry").unwrap();
	}

	Scan::Cache::Clear();

	let Healed = Scan::File::Parsed::<String>(
		"scan-test-config",

		&Ownership,

		|Source| Source.to_string(),
	)
	.expect("healed parse");

	assert_eq!(&*Healed, "ownership-v1");

	let Corrupt_Report = Scan::Cache::Collect();

	assert!(Corrupt_Report.Bounds.Corrupt_Removed >= 1);

	Scan::Cache::Clear();

	let Healed_Hit =
		Scan::File::Parsed::<String>("scan-test-config", &Ownership, |_| {
			panic!("healed record must be reused")
		})
		.expect("healed hit");

	assert_eq!(&*Healed_Hit, "ownership-v1");

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn InvalidateAnyBindsWorkspaceAndEvictsPersistentRecords() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanInvalidateAny");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let File = Root.join("source.rs");

	std::fs::write(&File, "alpha").unwrap();

	let First = Scan::File::Parsed::<String>(
		"scan-test-invalidate-any",

		&File,

		|Text| Text.to_string(),
	)
	.expect("first");

	assert_eq!(&*First, "alpha");

	Scan::Cache::Unbind();

	assert!(Scan::Cache::Invalidate_Any(&File) >= 1);

	let Second =
		Scan::File::Parsed::<String>("scan-test-invalidate-any", &File, |_| {
			String::from("after-invalidate")
		})
		.expect("second");

	assert_eq!(&*Second, "after-invalidate");

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CacheIntegrityHealsTruncatedAndForeignEntriesAndCollectsMetrics() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanIntegrity");

	Scan::Cache::Bind(&Root);

	let Dir = Root.join("Generated");

	std::fs::create_dir_all(&Dir).unwrap();

	let A = Dir.join("A.rs");

	let B = Dir.join("B.rs");

	std::fs::write(&A, "alpha").unwrap();

	std::fs::write(&B, "beta").unwrap();

	let _ = Scan::File::Parsed::<String>("scan-test-integrity", &A, |Text| {
		Text.to_string()
	})
	.expect("a");

	let _ = Scan::File::Parsed::<String>("scan-test-integrity", &B, |Text| {
		Text.to_string()
	})
	.expect("b");

	let (Digest_A, _) = Scan::Tree::Directory(&Dir).expect("directory");

	let Cache_Root = Scan::Cache::Bound_Root().expect("root");

	let Entries: Vec<std::path::PathBuf> =
		Hosted::Walk::FilesAny::Fn(&Cache_Root, &[])
			.into_iter()
			.filter(|Path| {
				Path.extension().and_then(|Each| Each.to_str()) == Some("entry")
			})
			.collect();

	assert!(Entries.len() >= 3);

	// Truncated and foreign-schema entries are both corrupt misses; corrupt
	// every slot so parsed rows and the directory manifest must all heal.
	for (Index, Path) in Entries.iter().enumerate() {
		if Index % 2 == 0 {
			std::fs::write(Path, b"{\"Schema\":").unwrap();
		} else {
			std::fs::write(Path, b"{\"Schema\":\"foreign/1\",\"Namespace\":\"collector-scan\",\"Name\":\"foreign\",\"Producer\":\"x\",\"Source\":\"x\",\"Payload\":null}").unwrap();
		}
	}

	Scan::Cache::Clear();

	let Healed_A =
		Scan::File::Parsed::<String>("scan-test-integrity", &A, |Text| {
			Text.to_string()
		})
		.expect("healed a");

	assert_eq!(&*Healed_A, "alpha");

	let Healed_B =
		Scan::File::Parsed::<String>("scan-test-integrity", &B, |Text| {
			Text.to_string()
		})
		.expect("healed b");

	assert_eq!(&*Healed_B, "beta");

	let (After_Digest, _) = Scan::Tree::Directory(&Dir).expect("after heal");

	assert_eq!(After_Digest, Digest_A);

	// Corrupt one persisted slot again so collection removes a corrupt record.
	std::fs::write(&Entries[0], b"{\"Schema\":\"foreign/2\"}").unwrap();

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert!(Report.Bounds.Corrupt_Removed >= 1);

	assert!(Report.Kept >= 1);

	let Metrics = Scan::Metrics::Snapshot();

	assert!(Metrics.Gc_Runs >= 1);

	assert!(Metrics.Gc_Kept >= 1);

	assert!(Metrics.Line().contains("gc_runs="));

	assert!(Metrics.Line().contains("gc_removed="));

	// Modified file: Collect_After_Write evicts stale parsed and directory
	// rows.
	std::fs::write(&A, "alpha-plus").unwrap();

	let After = Scan::Cache::Collect_After_Write(&Root);

	assert!(After.File_Evicted >= 1);

	assert!(After.Directory_Evicted >= 1);

	assert!(Scan::Metrics::Snapshot().Gc_Removed >= 2);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CollectUnboundPrunesStaleProcessRecordsAndCountsMetrics() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanUnboundCollect");

	let File = Root.join("source.txt");

	std::fs::write(&File, "alpha").unwrap();

	let _ = Scan::File::Parsed::<String>("scan-test-unbound", &File, |Text| {
		Text.to_string()
	})
	.expect("parse");

	let Dir = Root.join("Tree");

	std::fs::create_dir_all(&Dir).unwrap();

	std::fs::write(Dir.join("A.txt"), "one").unwrap();

	let _ = Scan::Tree::Directory(&Dir).expect("dir");

	std::fs::remove_file(&File).unwrap();

	std::fs::remove_dir_all(&Dir).unwrap();

	let Report = Scan::Cache::Collect();

	assert!(!Report.Bound);

	assert!(Report.Process_Pruned >= 1);

	assert!(Scan::Metrics::Snapshot().Gc_Runs >= 1);

	assert!(Scan::Metrics::Snapshot().Gc_Removed >= 1);

	assert!(
		Scan::File::Parsed::<String>("scan-test-unbound", &File, |Text| {
			Text.to_string()
		})
		.is_err()
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn ParsedAutoBindsWorkspaceRootAndReusesPersistentRecord() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanAutoBind");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	let File = Root.join("source.rs");

	std::fs::write(&File, "alpha").unwrap();

	// No explicit Bind: Parsed resolves the workspace root and binds itself.
	let First =
		Scan::File::Parsed::<String>("scan-test-autobind", &File, |Text| {
			Text.to_string()
		})
		.expect("first");

	assert_eq!(&*First, "alpha");

	assert!(Scan::Cache::Bound_Root().is_some());

	Scan::Cache::Clear();

	let Cached =
		Scan::File::Parsed::<String>("scan-test-autobind", &File, |_| {
			panic!("auto-bound persistent parsed metadata must be reused")
		})
		.expect("cached");

	assert_eq!(&*Cached, "alpha");

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CrossOwnerParsedKindsShareInvalidationAndGcMetrics() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanCrossOwner");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let Graph = Root.join("asset-graph.json");

	let Table = Root.join("resource-table.json");

	let Tauri = Root.join("tauri.conf.json");

	let Global = Root.join("global-api.json");

	let Effective = Root.join("effective.json");

	let Manifest = Root.join("manifest.json");

	let Package = Root.join("package.json");

	std::fs::write(&Graph, "graph-v1").unwrap();

	std::fs::write(&Table, "table-v1").unwrap();

	std::fs::write(&Tauri, "tauri-v1").unwrap();

	std::fs::write(&Global, "global-v1").unwrap();

	std::fs::write(&Effective, "effective-v1").unwrap();

	std::fs::write(&Manifest, "manifest-v1").unwrap();

	std::fs::write(&Package, "package-v1").unwrap();

	let Kinds = [
		("common-asset-graph", &Graph, "graph-v1"),

		("common-resource-table", &Table, "table-v1"),

		("rest-tauri-config", &Tauri, "tauri-v1"),

		("maintain-tauri-config-json", &Tauri, "tauri-v1"),

		("tauri-global-api-json", &Global, "global-v1"),

		("effective-request-json", &Effective, "effective-v1"),

		("contribution-manifest-json", &Manifest, "manifest-v1"),

		("watch-root-package-json", &Package, "package-v1"),

		("extension-browser-manifest-json", &Package, "package-v1"),
	];

	for (Kind, Path, Expected) in Kinds {
		let First =
			Scan::File::Parsed::<String>(Kind, Path, |Text| Text.to_string())
				.expect("first parse");

		assert_eq!(&*First, Expected);
	}

	let Before = Scan::Metrics::Snapshot();

	let Cached =
		Scan::File::Parsed::<String>("common-asset-graph", &Graph, |_| {
			panic!("unchanged parsed metadata must come from the cache")
		})
		.expect("cached parse");

	assert_eq!(&*Cached, "graph-v1");

	assert!(Scan::Metrics::Snapshot().Parsed_Hits > Before.Parsed_Hits);

	// One file changes and another vanishes: both stale parsed rows are
	// evicted, while the untouched Tauri and global-API rows stay kept.
	std::fs::write(&Graph, "graph-v2").unwrap();

	std::fs::remove_file(&Table).unwrap();

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert!(Report.File_Evicted >= 2);

	assert!(Report.Kept >= 7);

	let Metrics = Scan::Metrics::Snapshot();

	assert!(Metrics.Gc_Runs >= 1);

	assert!(Metrics.Gc_Removed >= 2);

	assert!(Metrics.Gc_Kept >= 3);

	// The changed file is reparsed on its next read and its fresh persistent
	// row is what the cold-cache assertion below reuses.
	let Reparsed_Graph =
		Scan::File::Parsed::<String>("common-asset-graph", &Graph, |_| {
			String::from("graph-v2")
		})
		.expect("reparsed graph");

	assert_eq!(&*Reparsed_Graph, "graph-v2");

	// A cross-owner write hook evicts both process and persistent rows.
	let _ = Scan::Cache::Note_Write(&Root, &[Tauri.clone()]);

	let Reparsed_Tauri = Scan::File::Parsed::<String>(
		"maintain-tauri-config-json",

		&Tauri,

		|_| String::from("tauri-reparsed"),
	)
	.expect("reparsed tauri");

	assert_eq!(&*Reparsed_Tauri, "tauri-reparsed");

	// Invalidate_Any evicts a single written path for every owner kind.
	let _ = Scan::Cache::Invalidate_Any(&Global);

	let Reparsed_Global =
		Scan::File::Parsed::<String>("tauri-global-api-json", &Global, |_| {
			String::from("global-reparsed")
		})
		.expect("reparsed global");

	assert_eq!(&*Reparsed_Global, "global-reparsed");

	let Before_Cold = Scan::Metrics::Snapshot();

	// Fresh persistent rows for the changed/reparsed files survive a cold
	// process cache and are reused without rerunning the parser.
	Scan::Cache::Clear();

	let Persistent_Graph =
		Scan::File::Parsed::<String>("common-asset-graph", &Graph, |_| {
			panic!("changed file persistent row must be reused")
		})
		.expect("persistent graph");

	assert_eq!(&*Persistent_Graph, "graph-v2");

	let Persistent_Tauri = Scan::File::Parsed::<String>(
		"maintain-tauri-config-json",

		&Tauri,

		|_| panic!("reparsed persistent row must be reused"),
	)
	.expect("persistent tauri");

	assert_eq!(&*Persistent_Tauri, "tauri-reparsed");

	let After_Cold = Scan::Metrics::Snapshot();

	assert!(
		After_Cold.Parsed_Persisted_Hits > Before_Cold.Parsed_Persisted_Hits
	);

	assert!(After_Cold.Parsed_Writes >= 9);

	let Line = After_Cold.Line();

	for Field in [
		"parsed_hits=",

		"parsed_misses=",

		"parsed_persisted_hits=",

		"parsed_persisted_misses=",

		"parsed_writes=",

		"gc_runs=",

		"gc_removed=",

		"gc_kept=",

		"gc_errors=",
	] {
		assert!(
			Line.contains(Field),

			"metrics line is missing {Field}: {Line}"
		);
	}

	// Corrupt every persisted slot; a new parsed kind recomputes and heals its
	// row, and collection removes the remaining corrupt rows with GC metrics.
	let Cache_Root = Scan::Cache::Bound_Root().expect("root");

	let Entries: Vec<std::path::PathBuf> =
		Hosted::Walk::FilesAny::Fn(&Cache_Root, &[])
			.into_iter()
			.filter(|Path| {
				Path.extension().and_then(|Each| Each.to_str()) == Some("entry")
			})
			.collect();

	assert!(Entries.len() >= 9);

	for Path in &Entries {
		std::fs::write(Path, b"{\"Schema\":").unwrap();
	}

	Scan::Cache::Clear();

	let Before_Heal = Scan::Metrics::Snapshot();

	let Healed =
		Scan::File::Parsed::<String>("common-asset-graph", &Graph, |_| {
			String::from("graph-healed")
		})
		.expect("healed graph");

	assert_eq!(&*Healed, "graph-healed");

	let After_Heal = Scan::Metrics::Snapshot();

	assert!(
		After_Heal.Parsed_Persisted_Misses
			> Before_Heal.Parsed_Persisted_Misses
	);

	assert!(After_Heal.Parsed_Writes > Before_Heal.Parsed_Writes);

	let Corrupt_Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Corrupt_Report.Bound);

	assert!(Corrupt_Report.Bounds.Corrupt_Removed >= 1);

	assert!(Corrupt_Report.Kept >= 1);

	assert!(Corrupt_Report.Errors == 0);

	let Gc = Scan::Metrics::Snapshot();

	assert!(Gc.Gc_Errors == 0);

	assert!(Gc.Gc_Runs >= 2);

	assert!(Gc.Gc_Removed >= 1);

	assert!(Gc.Gc_Kept >= 1);

	assert!(Gc.Line().contains("gc_runs="));

	Scan::Cache::Clear();

	let Healed_Hit =
		Scan::File::Parsed::<String>("common-asset-graph", &Graph, |_| {
			panic!("healed parsed row must be reused")
		})
		.expect("healed hit");

	assert_eq!(&*Healed_Hit, "graph-healed");

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn ParsedKindsInvalidateByPrefixAndDirectoryWriteAndCollectMetrics() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanPrefixGc");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let Dir = Root.join("Packages");

	std::fs::create_dir_all(&Dir).unwrap();

	let A = Dir.join("a.json");

	let B = Dir.join("b.json");

	let C = Dir.join("c.json");

	std::fs::write(&A, "alpha").unwrap();

	std::fs::write(&B, "beta").unwrap();

	std::fs::write(&C, "gamma").unwrap();

	let First_A = Scan::File::Parsed::<String>(
		"contribution-manifest-json",

		&A,

		|Text| Text.to_string(),
	)
	.expect("a");

	assert_eq!(&*First_A, "alpha");

	let First_B =
		Scan::File::Parsed::<String>("watch-root-package-json", &B, |Text| {
			Text.to_string()
		})
		.expect("b");

	assert_eq!(&*First_B, "beta");

	let First_C = Scan::File::Parsed::<String>(
		"extension-browser-manifest-json",

		&C,

		|Text| Text.to_string(),
	)
	.expect("c");

	assert_eq!(&*First_C, "gamma");

	let Sibling = Root.join("Packages2");

	std::fs::create_dir_all(&Sibling).unwrap();

	let S = Sibling.join("s.json");

	std::fs::write(&S, "sibling").unwrap();

	let First_S =
		Scan::File::Parsed::<String>("watch-root-package-json", &S, |Text| {
			Text.to_string()
		})
		.expect("sibling");

	assert_eq!(&*First_S, "sibling");

	assert!(Scan::Metrics::Snapshot().Parsed_Writes >= 3);

	let (Dir_Digest, _) = Scan::Tree::Directory(&Dir).expect("directory");

	// Note_Write evicts the written file's parsed rows and the immediate
	// parent directory manifest row, so both re-run on the next read.
	assert!(Scan::Cache::Note_Write(&Root, &[B.clone()]) >= 1);

	let Before_B = Scan::Metrics::Snapshot();

	let Rewritten_B =
		Scan::File::Parsed::<String>("watch-root-package-json", &B, |_| {
			String::from("beta-rewritten")
		})
		.expect("rewritten b");

	assert_eq!(&*Rewritten_B, "beta-rewritten");

	assert!(Scan::Metrics::Snapshot().Parsed_Misses > Before_B.Parsed_Misses);

	let Before_Tree = Scan::Metrics::Snapshot();

	let (After_Note_Digest, _) =
		Scan::Tree::Directory(&Dir).expect("directory after note write");

	assert_eq!(After_Note_Digest, Dir_Digest);

	let After_Tree = Scan::Metrics::Snapshot();

	assert!(After_Tree.Directory_Misses > Before_Tree.Directory_Misses);

	assert!(
		After_Tree.Directory_Persisted_Misses
			> Before_Tree.Directory_Persisted_Misses
	);

	// Prefix invalidation drops every parsed kind and directory row below it,
	// but must not evict a sibling whose path only shares a string prefix.
	assert!(Scan::Cache::Invalidate_Prefix(&Dir) >= 3);

	let Kept_Sibling =
		Scan::File::Parsed::<String>("watch-root-package-json", &S, |_| {
			panic!(
				"component-boundary sibling must survive prefix invalidation"
			)
		})
		.expect("kept sibling");

	assert_eq!(&*Kept_Sibling, "sibling");

	assert_eq!(Scan::Cache::Invalidate_Prefix(&Root.join("MissingPrefix")), 0);

	let Before_Prefix = Scan::Metrics::Snapshot();

	let Prefix_A =
		Scan::File::Parsed::<String>("contribution-manifest-json", &A, |_| {
			String::from("alpha-prefix")
		})
		.expect("prefix a");

	assert_eq!(&*Prefix_A, "alpha-prefix");

	let Prefix_B =
		Scan::File::Parsed::<String>("watch-root-package-json", &B, |_| {
			String::from("beta-prefix")
		})
		.expect("prefix b");

	assert_eq!(&*Prefix_B, "beta-prefix");

	let Prefix_C = Scan::File::Parsed::<String>(
		"extension-browser-manifest-json",

		&C,

		|_| String::from("gamma-prefix"),
	)
	.expect("prefix c");

	assert_eq!(&*Prefix_C, "gamma-prefix");

	let After_Prefix = Scan::Metrics::Snapshot();

	assert!(After_Prefix.Parsed_Misses - Before_Prefix.Parsed_Misses >= 3);

	assert!(
		After_Prefix.Parsed_Persisted_Misses
			- Before_Prefix.Parsed_Persisted_Misses
			>= 3
	);

	let (Fresh_Digest, _) =
		Scan::Tree::Directory(&Dir).expect("fresh directory");

	assert_eq!(Fresh_Digest, Dir_Digest);

	// One parsed file changes and another is removed: collection evicts both
	// stale parsed rows and the stale directory manifest, keeps the untouched
	// parsed kind, and reports the GC counters.
	std::fs::write(&C, "gamma-changed").unwrap();

	std::fs::remove_file(&A).unwrap();

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert!(Report.File_Evicted >= 2);

	assert!(Report.Directory_Evicted >= 1);

	assert!(Report.Kept >= 1);

	assert!(Report.Errors == 0);

	let Gc = Scan::Metrics::Snapshot();

	assert!(Gc.Gc_Runs >= 1);

	assert!(Gc.Gc_Removed >= 3);

	assert!(Gc.Gc_Kept >= 1);

	assert!(Gc.Gc_Errors == 0);

	assert!(Gc.Line().contains("parsed_writes="));

	assert!(Gc.Line().contains("gc_removed="));

	let Before_Hit = Scan::Metrics::Snapshot();

	Scan::Cache::Clear();

	let Kept_B =
		Scan::File::Parsed::<String>("watch-root-package-json", &B, |_| {
			panic!("kept parsed kind must be reused from the persistent cache")
		})
		.expect("kept b");

	assert_eq!(&*Kept_B, "beta-prefix");

	assert!(
		Scan::Metrics::Snapshot().Parsed_Persisted_Hits
			> Before_Hit.Parsed_Persisted_Hits
	);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn GlobMatchesCanonicalRowsAndSizeWalksSharedFiles() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanGlobSize");

	std::fs::create_dir_all(Root.join("Sub")).unwrap();

	std::fs::create_dir_all(Root.join("Target")).unwrap();

	std::fs::write(Root.join("A.txt"), "one").unwrap();

	std::fs::write(Root.join("Sub").join("D.txt"), "four").unwrap();

	std::fs::write(Root.join("Target").join("C.txt"), "skip").unwrap();

	for Directory in
		["node_modules", ".git", "dist", "out", "bin", "obj", "target"]
	{
		std::fs::create_dir_all(Root.join(Directory)).unwrap();

		std::fs::write(Root.join(Directory).join("Ignored.txt"), "ignored")
			.unwrap();
	}

	let Rows = |Pairs: &[(&str, &str)]| -> (String, u64) {
		let mut Sorted = Pairs.to_vec();

		Sorted.sort_by(|Left, Right| Left.0.cmp(Right.0));

		let mut Manifest: Vec<u8> = Vec::new();

		let mut Total = 0u64;

		for (Relative, Content) in Sorted {
			Manifest.extend_from_slice(Relative.as_bytes());

			Manifest.push(0);

			Manifest.extend_from_slice(
				Digest::Bytes::Fn(Content.as_bytes()).as_bytes(),
			);

			Manifest.push(b'\n');

			Total += Content.len() as u64;
		}

		(Digest::Bytes::Fn(&Manifest), Total)
	};

	// Build/cache directory names are pruned and rows are canonical.
	let (Expected_SHA, Expected_Bytes) =
		Rows(&[("A.txt", "one"), ("Sub/D.txt", "four")]);

	assert_eq!(
		Scan::Tree::Glob(&Root, "**/*.txt").expect("glob"),

		(Expected_SHA.clone(), Expected_Bytes)
	);

	assert_eq!(
		Scan::Tree::Glob(&Root, "**").expect("double star glob"),

		(Expected_SHA.clone(), Expected_Bytes)
	);

	assert_eq!(
		Scan::Tree::Directory(&Root).expect("directory prunes Target"),

		(Expected_SHA, Expected_Bytes)
	);

	let (Single_SHA, Single_Bytes) = Rows(&[("A.txt", "one")]);

	assert_eq!(
		Scan::Tree::Glob(&Root, "*.txt").expect("single glob"),

		(Single_SHA.clone(), Single_Bytes)
	);

	assert_eq!(
		Scan::Tree::Glob(&Root, "?.txt").expect("question glob"),

		(Single_SHA.clone(), Single_Bytes)
	);

	assert_eq!(
		Scan::Tree::Glob(&Root, "{A,Missing}.txt").expect("brace glob"),

		(Single_SHA.clone(), Single_Bytes)
	);

	assert_eq!(
		Scan::Tree::Glob(&Root, "A.txt").expect("exact root glob"),

		(Single_SHA, Single_Bytes)
	);

	// An empty match or absent base reports the empty digest, not the digest
	// of empty bytes.
	assert_eq!(
		Scan::Tree::Glob(&Root, "**/*.missing").expect("empty glob"),

		(String::new(), 0)
	);

	assert_eq!(
		Scan::Tree::Glob(&Root, "Absent/**/*.txt").expect("absent base glob"),

		(String::new(), 0)
	);

	let (Nested_SHA, Nested_Bytes) = Rows(&[("Sub/D.txt", "four")]);

	assert_eq!(
		Scan::Tree::Glob(&Root, "Sub/*.txt").expect("nested glob"),

		(Nested_SHA.clone(), Nested_Bytes)
	);

	assert_eq!(
		Scan::Tree::Glob(&Root, "Sub/D.txt").expect("exact nested glob"),

		(Nested_SHA.clone(), Nested_Bytes)
	);

	assert_eq!(
		Scan::Tree::Glob(&Root, "Sub/**/D.txt")
			.expect("middle double star glob"),

		(Nested_SHA.clone(), Nested_Bytes)
	);

	assert_eq!(
		Scan::Tree::Glob(&Root, "**/D.txt").expect("leading double star glob"),

		(Nested_SHA, Nested_Bytes)
	);

	assert!(
		matches!(Scan::Tree::Glob(&Root, "["), Err(Why) if Why.contains("["))
	);

	// Size follows the shared Files walker and sums regular files.
	assert_eq!(Scan::Size::Bytes(&Root.join("A.txt")).expect("file size"), 3);

	// Size walks every regular file (it does not prune build/cache
	// directories): A.txt 3 + Sub/D.txt 4 + Target/C.txt 4 + seven 7-byte
	// ignored files.
	assert_eq!(Scan::Size::Bytes(&Root).expect("tree size"), 60);

	let Empty = Root.join("Empty");

	std::fs::create_dir_all(&Empty).unwrap();

	assert_eq!(Scan::Size::Bytes(&Empty).expect("empty dir size"), 0);

	let Missing_Size = Scan::Size::Bytes(&Root.join("Missing"));

	assert!(
		matches!(&Missing_Size, Err(Why) if Why.kind() == std::io::ErrorKind::NotFound)
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CollectCountsManagerCorruptRemovalInGcMetrics() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanManagerGc");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let File = Root.join("source.txt");

	std::fs::write(&File, "alpha").unwrap();

	let _ =
		Scan::File::Parsed::<String>("scan-test-manager-gc", &File, |Text| {
			Text.to_string()
		})
		.expect("parse");

	let Cache_Root = Scan::Cache::Bound_Root().expect("root");

	let Entries: Vec<std::path::PathBuf> =
		Hosted::Walk::FilesAny::Fn(&Cache_Root, &[])
			.into_iter()
			.filter(|Path| {
				Path.extension().and_then(|Each| Each.to_str()) == Some("entry")
			})
			.collect();

	assert!(!Entries.is_empty());

	for Path in &Entries {
		std::fs::write(Path, b"{\"Schema\":").unwrap();
	}

	let Before = Scan::Metrics::Snapshot();

	let Report = Scan::Cache::Collect();

	assert!(Report.Bound);

	assert!(Report.Bounds.Corrupt_Removed >= 1);

	assert!(Report.File_Evicted == 0);

	assert!(Report.Directory_Evicted == 0);

	assert!(Report.Errors == 0);

	let After = Scan::Metrics::Snapshot();

	assert!(After.Gc_Removed.saturating_sub(Before.Gc_Removed) >= 1);

	assert!(After.Gc_Runs > Before.Gc_Runs);

	assert!(After.Gc_Errors == Before.Gc_Errors);

	// The manager snapshot is cumulative, but the GC delta must not count
	// the same manager removal again on a later collection pass.
	let Second = Scan::Cache::Collect();

	assert!(Second.Bounds.Corrupt_Removed >= 1);

	assert!(Second.Errors == 0);

	let After_Second = Scan::Metrics::Snapshot();

	assert_eq!(After_Second.Gc_Removed, After.Gc_Removed);

	assert_eq!(After_Second.Gc_Kept, After.Gc_Kept);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CollectEvictsInvalidScanEntryAndPreservesForeignNamespace() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanInvalid");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let Manager = Scan::Cache::Persistent().expect("persistent");

	let Invalid_Key = Hosted::Cache::Key::Key::Of(
		Scan::Cache::Namespace,

		"invalid-name-without-separator",

		Scan::Cache::Parsed_Producer,

		"source",
	)
	.expect("invalid key");

	Manager
		.Write(&Invalid_Key, &String::from("invalid-value"))
		.expect("write invalid entry");

	let Foreign_Key = Hosted::Cache::Key::Key::Of(
		"foreign-cache",

		"foreign|entry",

		"foreign/1",

		"source",
	)
	.expect("foreign key");

	Manager
		.Write(&Foreign_Key, &String::from("foreign-value"))
		.expect("write foreign entry");

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert!(Report.Invalid_Evicted >= 1);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.File_Evicted, 0);

	assert_eq!(Report.Directory_Evicted, 0);

	assert!(Report.Errors == 0);

	let Entries = Manager.Entries();

	assert!(Entries.iter().any(|Entry| {
		Entry.Namespace == "foreign-cache" && Entry.Name == "foreign|entry"
	}));

	assert!(!Entries.iter().any(|Entry| {
		Entry.Namespace == Scan::Cache::Namespace
			&& Entry.Name == "invalid-name-without-separator"
	}));

	match Manager.Read::<String>(&Foreign_Key) {
		Hosted::Cache::Manager::Read::Hit(Value) => {
			assert_eq!(Value, "foreign-value");
		},

		_ => panic!("foreign namespace entry must survive scan collection"),
	}

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn DigestDerivesFromCachedTextAndTextRefusesInvalidUTF8() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanTextDigest");

	let File = Root.join("text.txt");

	std::fs::write(&File, "alpha").unwrap();

	let Text = Scan::File::Text(&File).expect("text");

	assert_eq!(&*Text, "alpha");

	// Digest after Text derives the hash from the cached text without reading
	// the file again, and still reports a process hit.
	let Before = Scan::Metrics::Snapshot();

	let (SHA, Bytes) = Scan::File::Digest(&File).expect("digest from text");

	assert_eq!(SHA, Digest::Bytes::Fn(b"alpha"));

	assert_eq!(Bytes, 5);

	assert!(Scan::Metrics::Snapshot().File_Hits > Before.File_Hits);

	// Raw digest accepts bytes that are not UTF-8; Text and Parsed refuse them
	// without invoking the parser or poisoning the cache.
	let Invalid = Root.join("invalid.bin");

	std::fs::write(&Invalid, [0xFFu8, 0xFE, 0xFD]).unwrap();

	let (Raw_SHA, Raw_Bytes) =
		Scan::File::Digest(&Invalid).expect("raw digest");

	assert_eq!(Raw_SHA, Digest::Bytes::Fn(&[0xFFu8, 0xFE, 0xFD]));

	assert_eq!(Raw_Bytes, 3);

	let Before_Text = Scan::Metrics::Snapshot();

	assert!(Scan::File::Text(&Invalid).is_err());

	assert!(Scan::Metrics::Snapshot().Text_Misses > Before_Text.Text_Misses);

	let Before_Parsed = Scan::Metrics::Snapshot();

	assert!(
		Scan::File::Parsed::<String>(
			"scan-test-invalid-utf8",

			&Invalid,

			|_| panic!("invalid UTF-8 must fail before parsing"),
		)
		.is_err()
	);

	assert!(
		Scan::Metrics::Snapshot().Parsed_Misses > Before_Parsed.Parsed_Misses
	);

	std::fs::write(&Invalid, "now-valid").unwrap();

	assert_eq!(&*Scan::File::Text(&Invalid).expect("valid text"), "now-valid");

	let Parsed = Scan::File::Parsed::<String>(
		"scan-test-invalid-utf8",

		&Invalid,

		|Text| Text.to_string(),
	)
	.expect("valid parse");

	assert_eq!(&*Parsed, "now-valid");

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn NoteWriteRebindsAcrossWorkspaceRootsAndEvictsPersistentRows() {

	let _Guard = Lock();

	let RootA = crate::Support::Root::Fn("HostedScanMultiRootA");

	let RootB = crate::Support::Root::Fn("HostedScanMultiRootB");

	std::fs::write(RootA.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	std::fs::write(RootB.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	let A = RootA.join("a.json");

	let B = RootB.join("b.json");

	std::fs::write(&A, "alpha").unwrap();

	std::fs::write(&B, "beta").unwrap();

	Scan::Cache::Bind(&RootA);

	let Parsed_A =
		Scan::File::Parsed::<String>("scan-test-multi-root", &A, |Text| {
			Text.to_string()
		})
		.expect("a");

	assert_eq!(&*Parsed_A, "alpha");

	Scan::Cache::Bind(&RootB);

	let Parsed_B =
		Scan::File::Parsed::<String>("scan-test-multi-root", &B, |Text| {
			Text.to_string()
		})
		.expect("b");

	assert_eq!(&*Parsed_B, "beta");

	// Empty Note_Write still rebinds the requested root and evicts nothing.
	Scan::Cache::Bind(&RootA);

	let Expected_Root = Scan::Cache::Bound_Root().expect("root a");

	Scan::Cache::Bind(&RootB);

	assert_eq!(Scan::Cache::Note_Write(&RootA, &[]), 0);

	assert_eq!(Scan::Cache::Bound_Root(), Some(Expected_Root));

	Scan::Cache::Bind(&RootB);

	// Note_Write for RootA rebinds from RootB and evicts RootA's persistent
	// row.
	assert!(Scan::Cache::Note_Write(&RootA, &[A.clone()]) >= 1);

	let Rewritten_A =
		Scan::File::Parsed::<String>("scan-test-multi-root", &A, |_| {
			String::from("alpha-rewritten")
		})
		.expect("rewritten a");

	assert_eq!(&*Rewritten_A, "alpha-rewritten");

	Scan::Cache::Clear();

	let Persistent_A =
		Scan::File::Parsed::<String>("scan-test-multi-root", &A, |_| {
			panic!("fresh RootA persistent row must be reused")
		})
		.expect("persistent a");

	assert_eq!(&*Persistent_A, "alpha-rewritten");

	// RootB's persistent row remains intact under its own cache root.
	Scan::Cache::Bind(&RootB);

	Scan::Cache::Clear();

	let Persistent_B =
		Scan::File::Parsed::<String>("scan-test-multi-root", &B, |_| {
			panic!("RootB persistent row must be reused")
		})
		.expect("persistent b");

	assert_eq!(&*Persistent_B, "beta");

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&RootA);

	let _ = std::fs::remove_dir_all(&RootB);
}

#[test]
fn DirectoryManifestPersistsHealsCorruptionAndCountsMetrics() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanDirectoryMetrics");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let Dir = Root.join("Tree");

	std::fs::create_dir_all(&Dir).unwrap();

	let A = Dir.join("A.txt");

	std::fs::write(&A, "alpha").unwrap();

	std::fs::write(Dir.join("B.txt"), "beta").unwrap();

	let Before_First = Scan::Metrics::Snapshot();

	let (SHA, Bytes) = Scan::Tree::Directory(&Dir).expect("first directory");

	let After_First = Scan::Metrics::Snapshot();

	assert!(After_First.Directory_Misses > Before_First.Directory_Misses);

	assert!(After_First.Directory_Writes > Before_First.Directory_Writes);

	let Manifest = Scan::Tree::Manifest(&Dir).expect("manifest");

	let Before_Hit = Scan::Metrics::Snapshot();

	assert_eq!(
		Scan::Tree::Directory(&Dir).expect("cached directory"),

		(SHA.clone(), Bytes)
	);

	assert!(
		Scan::Metrics::Snapshot().Directory_Hits > Before_Hit.Directory_Hits
	);

	assert_eq!(Scan::Tree::Manifest(&Dir).expect("cached manifest"), Manifest);

	// Cold process cache still serves the persisted directory manifest.
	Scan::Cache::Clear();

	let Before_Persist = Scan::Metrics::Snapshot();

	assert_eq!(
		Scan::Tree::Directory(&Dir).expect("persisted directory"),

		(SHA.clone(), Bytes)
	);

	assert!(
		Scan::Metrics::Snapshot().Directory_Persisted_Hits
			> Before_Persist.Directory_Persisted_Hits
	);

	assert_eq!(
		Scan::Tree::Manifest(&Dir).expect("persisted manifest"),

		Manifest
	);

	// Corrupt the persisted directory envelope: the next cold read recomputes,
	// heals the record, and reports persistent miss/write metrics.
	let Cache_Root = Scan::Cache::Bound_Root().expect("root");

	let Entries: Vec<std::path::PathBuf> =
		Hosted::Walk::FilesAny::Fn(&Cache_Root, &[])
			.into_iter()
			.filter(|Path| {
				Path.extension().and_then(|Each| Each.to_str()) == Some("entry")
			})
			.collect();

	assert!(!Entries.is_empty());

	for Path in &Entries {
		std::fs::write(Path, b"{\"Schema\":").unwrap();
	}

	Scan::Cache::Clear();

	let Before_Heal = Scan::Metrics::Snapshot();

	assert_eq!(
		Scan::Tree::Directory(&Dir).expect("healed directory"),

		(SHA.clone(), Bytes)
	);

	let After_Heal = Scan::Metrics::Snapshot();

	assert!(
		After_Heal.Directory_Persisted_Misses
			> Before_Heal.Directory_Persisted_Misses
	);

	assert!(After_Heal.Directory_Writes > Before_Heal.Directory_Writes);

	assert_eq!(Scan::Tree::Manifest(&Dir).expect("healed manifest"), Manifest);

	Scan::Cache::Clear();

	let Before_Healed_Hit = Scan::Metrics::Snapshot();

	assert_eq!(
		Scan::Tree::Directory(&Dir).expect("healed persisted directory"),

		(SHA.clone(), Bytes)
	);

	assert!(
		Scan::Metrics::Snapshot().Directory_Persisted_Hits
			> Before_Healed_Hit.Directory_Persisted_Hits
	);

	// Exact-path directory invalidation evicts the directory row only; parsed
	// rows for files inside the directory survive and are reused.
	let Parsed_A =
		Scan::File::Parsed::<String>("scan-test-dir-metrics", &A, |Text| {
			Text.to_string()
		})
		.expect("parsed a");

	assert_eq!(&*Parsed_A, "alpha");

	assert!(Scan::Cache::Invalidate_Path(&Dir) >= 1);

	let Before_Recompute = Scan::Metrics::Snapshot();

	assert_eq!(
		Scan::Tree::Directory(&Dir).expect("recomputed directory"),

		(SHA.clone(), Bytes)
	);

	let After_Recompute = Scan::Metrics::Snapshot();

	assert!(
		After_Recompute.Directory_Misses > Before_Recompute.Directory_Misses
	);

	assert!(
		After_Recompute.Directory_Persisted_Misses
			> Before_Recompute.Directory_Persisted_Misses
	);

	let Kept_A =
		Scan::File::Parsed::<String>("scan-test-dir-metrics", &A, |_| {
			panic!(
				"parsed row inside a directory must survive exact-path invalidation"
			)
		})
		.expect("kept parsed a");

	assert_eq!(&*Kept_A, "alpha");

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert!(Report.Kept >= 2);

	assert_eq!(Report.Errors, 0);

	assert_eq!(Scan::Metrics::Snapshot().Gc_Errors, 0);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn LargeTextReaderParsesPooledJSONAndInvalidates() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanLargeText");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let File = Root.join("pooled.json");

	let Pool: Vec<String> = (0..5000usize)
		.map(|Index| {
			format!(
				"shared-pool-entry-{Index:04}-padding-padding-padding-padding"
			)
		})
		.collect();

	let Rows: Vec<serde_json::Value> = (0..1000usize)
		.map(|Index| {
			serde_json::json!({
				"Method":Index % 7,
				"Owner":0,
				"Reason":1,
				"ReturnType":2,
				"Shape":Index % 50
			})
		})
		.collect();

	let Text = serde_json::to_string(&serde_json::json!({
		"Pool":Pool,
		"Rows":Rows
	}))
	.expect("large pooled json");

	assert!(Text.len() > 300_000, "expected large text, got {}", Text.len());

	std::fs::write(&File, &Text).unwrap();

	let Before_Read = Scan::Metrics::Snapshot();

	let Read = Scan::File::Text(&File).expect("large text");

	assert_eq!(Read.len(), Text.len());

	assert_eq!(&*Read, Text.as_str());

	assert!(Scan::Metrics::Snapshot().Text_Misses > Before_Read.Text_Misses);

	let Before_Hit = Scan::Metrics::Snapshot();

	assert_eq!(
		&*Scan::File::Text(&File).expect("cached large text"),

		Text.as_str()
	);

	assert!(Scan::Metrics::Snapshot().Text_Hits > Before_Hit.Text_Hits);

	let Before_Digest = Scan::Metrics::Snapshot();

	let (SHA, Bytes) =
		Scan::File::Digest(&File).expect("digest from cached text");

	assert_eq!(SHA, Digest::Bytes::Fn(Text.as_bytes()));

	assert_eq!(Bytes, Text.len() as u64);

	assert!(Scan::Metrics::Snapshot().File_Hits > Before_Digest.File_Hits);

	let Parsed = Scan::File::Parsed::<serde_json::Value>(
		"scan-test-large-pooled-json",

		&File,

		|Source| serde_json::from_str(Source).expect("valid pooled json"),
	)
	.expect("parsed pooled json");

	assert_eq!(
		Parsed
			.get("Rows")
			.and_then(|Each| Each.as_array())
			.map(|Each| Each.len()),

		Some(1000)
	);

	assert_eq!(
		Parsed
			.get("Pool")
			.and_then(|Each| Each.as_array())
			.map(|Each| Each.len()),

		Some(5000)
	);

	let Before_Persist = Scan::Metrics::Snapshot();

	Scan::Cache::Clear();

	let Cached = Scan::File::Parsed::<serde_json::Value>(
		"scan-test-large-pooled-json",

		&File,

		|_| {
			panic!(
				"unchanged large pooled JSON must come from the persistent cache"
			)
		},
	)
	.expect("persistent pooled json");

	assert_eq!(
		Cached
			.get("Rows")
			.and_then(|Each| Each.as_array())
			.map(|Each| Each.len()),

		Some(1000)
	);

	assert!(
		Scan::Metrics::Snapshot().Parsed_Persisted_Hits
			> Before_Persist.Parsed_Persisted_Hits
	);

	let Mutated =
		Text.replacen("shared-pool-entry-0000", "mutated-pool-entry-0000", 1);

	assert_ne!(Mutated, Text);

	std::fs::write(&File, &Mutated).unwrap();

	let Before_Collect = Scan::Metrics::Snapshot();

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert!(Report.File_Evicted >= 1);

	assert_eq!(Report.Errors, 0);

	assert!(Scan::Metrics::Snapshot().Gc_Removed > Before_Collect.Gc_Removed);

	assert_eq!(
		&*Scan::File::Text(&File).expect("mutated text"),

		Mutated.as_str()
	);

	let (Mutated_SHA, Mutated_Bytes) =
		Scan::File::Digest(&File).expect("mutated digest");

	assert_eq!(Mutated_SHA, Digest::Bytes::Fn(Mutated.as_bytes()));

	assert_eq!(Mutated_Bytes, Mutated.len() as u64);

	let Mutated_Value = Scan::File::Parsed::<serde_json::Value>(
		"scan-test-large-pooled-json",

		&File,

		|Source| serde_json::from_str(Source).expect("valid mutated json"),
	)
	.expect("mutated pooled json");

	assert_eq!(
		Mutated_Value
			.get("Pool")
			.and_then(|Each| Each.as_array())
			.and_then(|Each| Each.first())
			.and_then(|Each| Each.as_str()),

		Some("mutated-pool-entry-0000-padding-padding-padding-padding")
	);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CollectUnboundPrunesStaleDirectoryProcessRecord() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanStaleDirectory");

	let Dir = Root.join("Tree");

	std::fs::create_dir_all(&Dir).unwrap();

	let A = Dir.join("A.txt");

	std::fs::write(&A, "one").unwrap();

	let (First, _) = Scan::Tree::Directory(&Dir).expect("first directory");

	let (Files, Directories, _) = Scan::Cache::Counts();

	assert!(Files >= 1);

	assert!(Directories >= 1);

	std::fs::write(&A, "two-plus").unwrap();

	let Report = Scan::Cache::Collect();

	assert!(!Report.Bound);

	assert!(Report.Process_Pruned >= 2);

	assert_eq!(Scan::Cache::Counts().1, 0);

	assert!(Scan::Metrics::Snapshot().Gc_Runs >= 1);

	assert!(Scan::Metrics::Snapshot().Gc_Removed >= 2);

	let (Second, _) = Scan::Tree::Directory(&Dir).expect("second directory");

	assert_ne!(Second, First);

	// The bound path prunes the stale process records and evicts the stale
	// persistent directory manifest in one collection pass.
	Scan::Cache::Bind(&Root);

	Scan::Cache::Clear();

	let _ = Scan::Tree::Directory(&Dir).expect("bound directory");

	std::fs::write(&A, "three").unwrap();

	let Bound_Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Bound_Report.Bound);

	assert!(Bound_Report.Process_Pruned >= 2);

	assert!(Bound_Report.Directory_Evicted >= 1);

	assert_eq!(Bound_Report.Errors, 0);

	assert_eq!(Scan::Cache::Counts().1, 0);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn PersistedCorruptPayloadsHealForParsedAndDirectoryRecords() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanPayloadHeal");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let Dir = Root.join("Dir");

	std::fs::create_dir_all(&Dir).unwrap();

	let A = Dir.join("A.txt");

	std::fs::write(&A, "alpha").unwrap();

	std::fs::write(Dir.join("B.txt"), "beta").unwrap();

	let Parsed =
		Scan::File::Parsed::<String>("scan-test-payload-heal", &A, |Text| {
			Text.to_string()
		})
		.expect("parsed");

	assert_eq!(&*Parsed, "alpha");

	let (Original_SHA, Original_Bytes) =
		Scan::Tree::Directory(&Dir).expect("directory");

	let Cache_Root = Scan::Cache::Bound_Root().expect("root");

	let Entries: Vec<std::path::PathBuf> =
		Hosted::Walk::FilesAny::Fn(&Cache_Root, &[])
			.into_iter()
			.filter(|Path| {
				Path.extension().and_then(|Each| Each.to_str()) == Some("entry")
			})
			.collect();

	assert!(Entries.len() >= 2);

	// Keep every envelope valid but replace each payload with the wrong type:
	// both parsed and directory reads must treat these as corrupt misses and
	// heal.
	for Path in &Entries {
		let Text = std::fs::read_to_string(Path).unwrap();

		let mut Envelope: serde_json::Value =
			serde_json::from_str(&Text).unwrap();

		Envelope["Payload"] =
			serde_json::json!({"Unexpected":"corrupt-payload"});

		std::fs::write(Path, serde_json::to_string(&Envelope).unwrap())
			.unwrap();
	}

	Scan::Cache::Clear();

	let Before_Heal = Scan::Metrics::Snapshot();

	let Healed_A =
		Scan::File::Parsed::<String>("scan-test-payload-heal", &A, |_| {
			String::from("alpha-healed")
		})
		.expect("healed parsed");

	assert_eq!(&*Healed_A, "alpha-healed");

	let (Healed_SHA, Healed_Bytes) =
		Scan::Tree::Directory(&Dir).expect("healed directory");

	assert_eq!(
		(Healed_SHA, Healed_Bytes),

		(Original_SHA.clone(), Original_Bytes)
	);

	let After_Heal = Scan::Metrics::Snapshot();

	assert!(
		After_Heal.Parsed_Persisted_Misses
			> Before_Heal.Parsed_Persisted_Misses
	);

	assert!(After_Heal.Parsed_Writes > Before_Heal.Parsed_Writes);

	assert!(
		After_Heal.Directory_Persisted_Misses
			> Before_Heal.Directory_Persisted_Misses
	);

	assert!(After_Heal.Directory_Writes > Before_Heal.Directory_Writes);

	Scan::Cache::Clear();

	let Before_Hits = Scan::Metrics::Snapshot();

	let Hit_A =
		Scan::File::Parsed::<String>("scan-test-payload-heal", &A, |_| {
			panic!("healed parsed payload must be reused")
		})
		.expect("healed parsed hit");

	assert_eq!(&*Hit_A, "alpha-healed");

	let (Hit_SHA, _) =
		Scan::Tree::Directory(&Dir).expect("healed directory hit");

	assert_eq!(Hit_SHA, Original_SHA);

	let After_Hits = Scan::Metrics::Snapshot();

	assert!(
		After_Hits.Parsed_Persisted_Hits > Before_Hits.Parsed_Persisted_Hits
	);

	assert!(
		After_Hits.Directory_Persisted_Hits
			> Before_Hits.Directory_Persisted_Hits
	);

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert!(Report.Kept >= 2);

	assert_eq!(Report.Errors, 0);

	assert_eq!(Scan::Metrics::Snapshot().Gc_Errors, 0);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn EmptyDirectoryDigestsEmptyBytesWhileEmptyGlobIsEmpty() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanEmpty");

	let Empty = Root.join("Empty");

	std::fs::create_dir_all(&Empty).unwrap();

	let (SHA, Bytes) = Scan::Tree::Directory(&Empty).expect("empty directory");

	assert_eq!(SHA, Digest::Bytes::Fn(b""));

	assert_eq!(Bytes, 0);

	assert_eq!(
		Scan::Tree::Manifest(&Empty).expect("empty manifest"),

		Vec::<u8>::new()
	);

	assert_eq!(
		Scan::Tree::Glob(&Empty, "**/*").expect("empty glob"),

		(String::new(), 0)
	);

	let File = Root.join("File.txt");

	std::fs::write(&File, "x").unwrap();

	assert!(Scan::Tree::Directory(&File).is_err());

	let Missing_Directory = Scan::Tree::Directory(&Root.join("Missing"));

	assert!(matches!(&Missing_Directory, Err(Why) if Why.contains("Missing")));

	let Missing_Manifest = Scan::Tree::Manifest(&Root.join("Missing"));

	assert!(matches!(&Missing_Manifest, Err(Why) if Why.contains("Missing")));

	assert!(Scan::File::Digest(&Empty).is_err());

	assert!(Scan::File::Text(&Empty).is_err());

	assert!(
		Scan::File::Parsed::<String>("scan-test-dir-error", &Empty, |_| {
			panic!("a directory path must fail before parsing")
		})
		.is_err()
	);

	let Empty_File = Root.join("Empty.txt");

	std::fs::write(&Empty_File, b"").unwrap();

	assert_eq!(&*Scan::File::Text(&Empty_File).expect("empty text"), "");

	let Empty_Parsed = Scan::File::Parsed::<usize>(
		"scan-test-empty-file",

		&Empty_File,

		|Text| Text.len(),
	)
	.expect("empty parsed");

	assert_eq!(*Empty_Parsed, 0);

	let (Empty_SHA, Empty_Bytes) =
		Scan::File::Digest(&Empty_File).expect("empty file digest");

	assert_eq!(Empty_SHA, Digest::Bytes::Fn(b""));

	assert_eq!(Empty_Bytes, 0);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn UnbindKeepsProcessCacheAndStopsPersistentReuse() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanUnbind");

	Scan::Cache::Bind(&Root);

	let File = Root.join("source.txt");

	std::fs::write(&File, "alpha").unwrap();

	let First =
		Scan::File::Parsed::<String>("scan-test-unbind", &File, |Text| {
			Text.to_string()
		})
		.expect("first");

	assert_eq!(&*First, "alpha");

	Scan::Cache::Unbind();

	assert!(Scan::Cache::Bound_Root().is_none());

	assert!(Scan::Cache::Persistent().is_none());

	assert!(!Scan::Cache::Ensure_Bound(&File));

	let Before_Hit = Scan::Metrics::Snapshot();

	let Process_Hit =
		Scan::File::Parsed::<String>("scan-test-unbind", &File, |_| {
			panic!("process cache must survive Unbind")
		})
		.expect("process hit");

	assert_eq!(&*Process_Hit, "alpha");

	assert!(Scan::Metrics::Snapshot().Parsed_Hits > Before_Hit.Parsed_Hits);

	Scan::Cache::Clear();

	assert_eq!(Scan::Cache::Counts(), (0, 0, 0));

	let Before_Unbound = Scan::Metrics::Snapshot();

	let Recomputed =
		Scan::File::Parsed::<String>("scan-test-unbind", &File, |_| {
			String::from("unbound-recomputed")
		})
		.expect("unbound parse");

	assert_eq!(&*Recomputed, "unbound-recomputed");

	let After_Unbound = Scan::Metrics::Snapshot();

	assert!(Scan::Cache::Bound_Root().is_none());

	assert_eq!(
		After_Unbound.Parsed_Persisted_Hits,

		Before_Unbound.Parsed_Persisted_Hits
	);

	assert_eq!(
		After_Unbound.Parsed_Persisted_Misses,

		Before_Unbound.Parsed_Persisted_Misses
	);

	// Re-binding the root reuses the persistent record written before Unbind.
	Scan::Cache::Bind(&Root);

	Scan::Cache::Clear();

	let Before_Rebind = Scan::Metrics::Snapshot();

	let Persisted =
		Scan::File::Parsed::<String>("scan-test-unbind", &File, |_| {
			panic!("re-bound root must reuse its persistent record")
		})
		.expect("rebound persistent");

	assert_eq!(&*Persisted, "alpha");

	assert!(
		Scan::Metrics::Snapshot().Parsed_Persisted_Hits
			> Before_Rebind.Parsed_Persisted_Hits
	);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CollectPreservesUnknownScanProducerAndNamespaceScopedInvalidation() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanNamespaceScope");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let File = Root.join("file.txt");

	std::fs::write(&File, "alpha").unwrap();

	let Parsed = Scan::File::Parsed::<String>(
		"scan-test-namespace-scope",

		&File,

		|Text| Text.to_string(),
	)
	.expect("parsed");

	assert_eq!(&*Parsed, "alpha");

	let Manager = Scan::Cache::Persistent().expect("persistent");

	let Foreign_Key = Hosted::Cache::Key::Key::Of(
		"foreign-cache",

		&format!("foreign|{}", File.display()),

		"foreign/1",

		"source",
	)
	.expect("foreign key");

	Manager
		.Write(&Foreign_Key, &String::from("foreign-value"))
		.expect("write foreign entry");

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert!(Report.Kept >= 1);

	assert_eq!(Report.File_Evicted, 0);

	assert_eq!(Report.Errors, 0);

	match Manager.Read::<String>(&Foreign_Key) {
		Hosted::Cache::Manager::Read::Hit(Value) => {
			assert_eq!(Value, "foreign-value");
		},

		_ => panic!("foreign namespace entry must survive scan collection"),
	}

	// Exact-path invalidation evicts only scan-namespace records for the path;
	// a foreign-namespace record naming the same path is left untouched.
	assert!(Scan::Cache::Invalidate_Path(&File) >= 1);

	match Manager.Read::<String>(&Foreign_Key) {
		Hosted::Cache::Manager::Read::Hit(Value) => {
			assert_eq!(Value, "foreign-value");
		},

		_ => panic!("foreign namespace entry must survive path invalidation"),
	}

	// A forward-compatible unknown producer inside the scan namespace is kept
	// by collection rather than classified as stale or invalid.
	let Unknown_Key = Hosted::Cache::Key::Key::Of(
		Scan::Cache::Namespace,

		&format!("unknown|{}", File.display()),

		"land.scan.unknown/1",

		"source",
	)
	.expect("unknown key");

	Manager
		.Write(&Unknown_Key, &String::from("unknown-value"))
		.expect("write unknown entry");

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert!(Report.Kept >= 1);

	assert_eq!(Report.File_Evicted, 0);

	assert_eq!(Report.Invalid_Evicted, 0);

	assert_eq!(Report.Errors, 0);

	match Manager.Read::<String>(&Unknown_Key) {
		Hosted::Cache::Manager::Read::Hit(Value) => {
			assert_eq!(Value, "unknown-value");
		},

		_ => panic!("unknown scan producer entry must survive scan collection"),
	}

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn MetricsResetZeroesEveryScanCounter() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanMetricsReset");

	let File = Root.join("file.txt");

	std::fs::write(&File, "alpha").unwrap();

	let _ = Scan::File::Text(&File).expect("text");

	let _ = Scan::File::Digest(&File).expect("digest");

	let _ = Scan::File::Parsed::<String>(
		"scan-test-metrics-reset",

		&File,

		|Text| Text.to_string(),
	)
	.expect("parsed");

	let Before = Scan::Metrics::Snapshot();

	assert!(Before.File_Hits > 0 || Before.File_Misses > 0);

	assert!(Before.Text_Misses > 0);

	assert!(Before.Parsed_Misses > 0);

	Scan::Metrics::Reset();

	let Reset = Scan::Metrics::Snapshot();

	assert_eq!(Reset, Default::default());

	let Line = Reset.Line();

	assert!(Line.starts_with("scan_cache "));

	assert!(Line.contains("file_hits=0"));

	assert!(Line.contains("gc_runs=0"));

	assert_eq!(Scan::Metrics::Line(), Line);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn NoteWriteInvalidatesMultiplePathsAndParents() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanNoteWriteMulti");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let D1 = Root.join("D1");

	let D2 = Root.join("D2");

	std::fs::create_dir_all(&D1).unwrap();

	std::fs::create_dir_all(&D2).unwrap();

	let A = D1.join("A.json");

	let B = D2.join("B.json");

	std::fs::write(&A, "alpha").unwrap();

	std::fs::write(&B, "beta").unwrap();

	let S = D1.join("S.json");

	std::fs::write(&S, "sibling").unwrap();

	let First_S =
		Scan::File::Parsed::<String>("scan-test-note-multi", &S, |Text| {
			Text.to_string()
		})
		.expect("first sibling");

	assert_eq!(&*First_S, "sibling");

	let First_A =
		Scan::File::Parsed::<String>("scan-test-note-multi", &A, |Text| {
			Text.to_string()
		})
		.expect("first a");

	assert_eq!(&*First_A, "alpha");

	let First_B =
		Scan::File::Parsed::<String>("scan-test-note-multi", &B, |Text| {
			Text.to_string()
		})
		.expect("first b");

	assert_eq!(&*First_B, "beta");

	let (Digest_D1, _) = Scan::Tree::Directory(&D1).expect("directory d1");

	let (Digest_D2, _) = Scan::Tree::Directory(&D2).expect("directory d2");

	let Removed = Scan::Cache::Note_Write(&Root, &[A.clone(), B.clone()]);

	assert!(Removed >= 4);

	let Kept_S =
		Scan::File::Parsed::<String>("scan-test-note-multi", &S, |_| {
			panic!(
				"sibling parsed row must survive parent directory invalidation"
			)
		})
		.expect("kept sibling");

	assert_eq!(&*Kept_S, "sibling");

	let Before_Reparse = Scan::Metrics::Snapshot();

	let New_A =
		Scan::File::Parsed::<String>("scan-test-note-multi", &A, |_| {
			String::from("alpha-rewritten")
		})
		.expect("new a");

	assert_eq!(&*New_A, "alpha-rewritten");

	let New_B =
		Scan::File::Parsed::<String>("scan-test-note-multi", &B, |_| {
			String::from("beta-rewritten")
		})
		.expect("new b");

	assert_eq!(&*New_B, "beta-rewritten");

	let After_Reparse = Scan::Metrics::Snapshot();

	assert!(After_Reparse.Parsed_Misses >= Before_Reparse.Parsed_Misses + 2);

	assert!(
		After_Reparse.Parsed_Persisted_Misses
			>= Before_Reparse.Parsed_Persisted_Misses + 2
	);

	let Before_Tree = Scan::Metrics::Snapshot();

	let (After_D1, _) = Scan::Tree::Directory(&D1).expect("recomputed d1");

	let (After_D2, _) = Scan::Tree::Directory(&D2).expect("recomputed d2");

	assert_eq!(After_D1, Digest_D1);

	assert_eq!(After_D2, Digest_D2);

	let After_Tree = Scan::Metrics::Snapshot();

	assert!(After_Tree.Directory_Misses >= Before_Tree.Directory_Misses + 2);

	assert!(
		After_Tree.Directory_Persisted_Misses
			>= Before_Tree.Directory_Persisted_Misses + 2
	);

	Scan::Cache::Clear();

	let Hit_A =
		Scan::File::Parsed::<String>("scan-test-note-multi", &A, |_| {
			panic!("rewritten parsed a must be reused")
		})
		.expect("hit a");

	assert_eq!(&*Hit_A, "alpha-rewritten");

	let Hit_B =
		Scan::File::Parsed::<String>("scan-test-note-multi", &B, |_| {
			panic!("rewritten parsed b must be reused")
		})
		.expect("hit b");

	assert_eq!(&*Hit_B, "beta-rewritten");

	let Hit_S =
		Scan::File::Parsed::<String>("scan-test-note-multi", &S, |_| {
			panic!(
				"sibling persistent parsed row must survive parent invalidation"
			)
		})
		.expect("hit sibling");

	assert_eq!(&*Hit_S, "sibling");

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn FingerprintOfTracksTreeChanges() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanFingerprint");

	let Dir = Root.join("Tree");

	std::fs::create_dir_all(&Dir).unwrap();

	let A = Dir.join("A.txt");

	std::fs::write(&A, "one").unwrap();

	let First = Scan::Tree::Fingerprint_Of(&Dir).expect("first fingerprint");

	assert!(First.is_some());

	let Again = Scan::Tree::Fingerprint_Of(&Dir).expect("again fingerprint");

	assert_eq!(Again, First);

	std::fs::write(&A, "two").unwrap();

	let Changed =
		Scan::Tree::Fingerprint_Of(&Dir).expect("changed fingerprint");

	assert!(Changed.is_some());

	assert_ne!(Changed, First);

	let File = Root.join("file.txt");

	std::fs::write(&File, "x").unwrap();

	assert!(Scan::Tree::Fingerprint_Of(&File).is_err());

	assert!(Scan::Tree::Fingerprint_Of(&Root.join("Missing")).is_err());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn InvalidateAnyWithoutWorkspaceEvictsProcessRecord() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanInvalidateAnyUnbound");

	let File = Root.join("file.txt");

	std::fs::write(&File, "alpha").unwrap();

	let First = Scan::File::Parsed::<String>(
		"scan-test-invalidate-any-unbound",

		&File,

		|Text| Text.to_string(),
	)
	.expect("first");

	assert_eq!(&*First, "alpha");

	assert!(Scan::Cache::Bound_Root().is_none());

	assert!(Scan::Cache::Invalidate_Any(&File) >= 1);

	assert!(Scan::Cache::Bound_Root().is_none());

	let Second = Scan::File::Parsed::<String>(
		"scan-test-invalidate-any-unbound",

		&File,

		|_| String::from("after-invalidate"),
	)
	.expect("second");

	assert_eq!(&*Second, "after-invalidate");

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn TreeDirectoryAutoBindsWorkspaceRootAndReusesPersistentManifest() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanTreeAutoBind");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	let Dir = Root.join("Tree");

	std::fs::create_dir_all(&Dir).unwrap();

	std::fs::write(Dir.join("A.txt"), "alpha").unwrap();

	let (SHA, Bytes) = Scan::Tree::Directory(&Dir).expect("first directory");

	assert!(Scan::Cache::Bound_Root().is_some());

	let Manifest = Scan::Tree::Manifest(&Dir).expect("manifest");

	Scan::Cache::Clear();

	let Before = Scan::Metrics::Snapshot();

	let (Cached, Cached_Bytes) =
		Scan::Tree::Directory(&Dir).expect("persisted directory");

	assert_eq!((Cached, Cached_Bytes), (SHA, Bytes));

	assert!(
		Scan::Metrics::Snapshot().Directory_Persisted_Hits
			> Before.Directory_Persisted_Hits
	);

	assert_eq!(
		Scan::Tree::Manifest(&Dir).expect("persisted manifest"),

		Manifest
	);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn BindSameRootPreservesProcessCacheAndPersistentRecord() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanBindIdempotent");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	let File = Root.join("file.txt");

	std::fs::write(&File, "alpha").unwrap();

	Scan::Cache::Bind(&Root);

	let First = Scan::File::Parsed::<String>(
		"scan-test-bind-idempotent",

		&File,

		|Text| Text.to_string(),
	)
	.expect("first");

	assert_eq!(&*First, "alpha");

	let Expected_Root = Scan::Cache::Bound_Root().expect("root");

	assert!(Scan::Cache::Persistent().is_some());

	Scan::Cache::Bind(&Root);

	assert_eq!(Scan::Cache::Bound_Root(), Some(Expected_Root.clone()));

	assert!(Scan::Cache::Ensure_Bound(&File));

	assert_eq!(Scan::Cache::Bound_Root(), Some(Expected_Root));

	let Before_Process = Scan::Metrics::Snapshot();

	let Process_Hit = Scan::File::Parsed::<String>(
		"scan-test-bind-idempotent",

		&File,

		|_| panic!("process cache must survive re-binding the same root"),
	)
	.expect("process hit");

	assert_eq!(&*Process_Hit, "alpha");

	assert!(Scan::Metrics::Snapshot().Parsed_Hits > Before_Process.Parsed_Hits);

	Scan::Cache::Clear();

	let Before_Persistent = Scan::Metrics::Snapshot();

	let Persistent_Hit = Scan::File::Parsed::<String>(
		"scan-test-bind-idempotent",

		&File,

		|_| panic!("persistent record must survive re-binding the same root"),
	)
	.expect("persistent hit");

	assert_eq!(&*Persistent_Hit, "alpha");

	assert!(
		Scan::Metrics::Snapshot().Parsed_Persisted_Hits
			> Before_Persistent.Parsed_Persisted_Hits
	);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CollectAggregatesCorruptInvalidStaleAndDirectoryMetrics() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanCombinedCollect");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let Dir = Root.join("Dir");

	std::fs::create_dir_all(&Dir).unwrap();

	let A = Dir.join("A.txt");

	let B = Dir.join("B.txt");

	std::fs::write(&A, "alpha").unwrap();

	std::fs::write(&B, "beta").unwrap();

	let _ = Scan::File::Parsed::<String>(
		"scan-test-combined-collect",

		&A,

		|Text| Text.to_string(),
	)
	.expect("parsed a");

	let _ = Scan::File::Parsed::<String>(
		"scan-test-combined-collect",

		&B,

		|Text| Text.to_string(),
	)
	.expect("parsed b");

	let _ = Scan::Tree::Directory(&Dir).expect("directory");

	let Manager = Scan::Cache::Persistent().expect("persistent");

	let Invalid_Key = Hosted::Cache::Key::Key::Of(
		Scan::Cache::Namespace,

		"invalid-without-separator",

		Scan::Cache::Parsed_Producer,

		"source",
	)
	.expect("invalid key");

	Manager
		.Write(&Invalid_Key, &String::from("invalid"))
		.expect("write invalid");

	let Foreign_Key = Hosted::Cache::Key::Key::Of(
		"foreign-cache",

		"foreign|entry",

		"foreign/1",

		"source",
	)
	.expect("foreign key");

	Manager
		.Write(&Foreign_Key, &String::from("foreign"))
		.expect("write foreign");

	let Cache_Root = Scan::Cache::Bound_Root().expect("root");

	let Entries: Vec<std::path::PathBuf> =
		Hosted::Walk::FilesAny::Fn(&Cache_Root, &[])
			.into_iter()
			.filter(|Path| {
				Path.extension().and_then(|Each| Each.to_str()) == Some("entry")
			})
			.collect();

	let mut Corrupted = 0usize;

	for Path in &Entries {
		let Text = std::fs::read_to_string(Path).unwrap();

		let Ok(Envelope) = serde_json::from_str::<serde_json::Value>(&Text)

		else {
			continue;
		};

		if Envelope.get("Namespace").and_then(|Each| Each.as_str())

			== Some("foreign-cache")

		{
			std::fs::write(Path, b"{\"Schema\":").unwrap();

			Corrupted += 1;
		}
	}

	assert!(Corrupted >= 1);

	std::fs::write(&A, "alpha-changed").unwrap();

	std::fs::remove_file(&B).unwrap();

	let Before = Scan::Metrics::Snapshot();

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert_eq!(Report.File_Evicted, 2);

	assert_eq!(Report.Directory_Evicted, 1);

	assert_eq!(Report.Invalid_Evicted, 1);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Errors, 0);

	assert!(Report.Bounds.Corrupt_Removed >= 1);

	let After = Scan::Metrics::Snapshot();

	assert!(After.Gc_Removed.saturating_sub(Before.Gc_Removed) >= 5);

	assert_eq!(After.Gc_Kept, Before.Gc_Kept);

	assert_eq!(After.Gc_Errors, Before.Gc_Errors);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CollectEvictsDirectoryManifestAfterDirectoryRemoval() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanDirectoryRemoval");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let Dir = Root.join("Dir");

	std::fs::create_dir_all(&Dir).unwrap();

	std::fs::write(Dir.join("A.txt"), "alpha").unwrap();

	let _ = Scan::Tree::Directory(&Dir).expect("directory");

	std::fs::remove_dir_all(&Dir).unwrap();

	let Before = Scan::Metrics::Snapshot();

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert!(Report.Directory_Evicted >= 1);

	assert_eq!(Report.File_Evicted, 0);

	assert_eq!(Report.Invalid_Evicted, 0);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Errors, 0);

	assert!(Report.Process_Pruned >= 1);

	assert!(Scan::Metrics::Snapshot().Gc_Removed > Before.Gc_Removed);

	assert!(Scan::Tree::Directory(&Dir).is_err());

	assert!(Scan::Tree::Manifest(&Dir).is_err());

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn SourceOfTracksFileStampChanges() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanSourceOf");

	let File = Root.join("file.txt");

	std::fs::write(&File, "alpha").unwrap();

	let First = Hosted::Derivation::Incremental::Stamp::Read(&File)
		.expect("first stamp");

	let First_Source = Scan::Cache::Source_Of(&First);

	let Again = Hosted::Derivation::Incremental::Stamp::Read(&File)
		.expect("again stamp");

	assert_eq!(Scan::Cache::Source_Of(&Again), First_Source);

	std::fs::write(&File, "alpha-plus").unwrap();

	let Changed = Hosted::Derivation::Incremental::Stamp::Read(&File)
		.expect("changed stamp");

	assert_ne!(Scan::Cache::Source_Of(&Changed), First_Source);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn InvalidatePrefixUnboundEvictsProcessRecords() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanPrefixUnbound");

	let Dir = Root.join("Dir");

	std::fs::create_dir_all(&Dir).unwrap();

	let A = Dir.join("A.txt");

	std::fs::write(&A, "alpha").unwrap();

	let First =
		Scan::File::Parsed::<String>("scan-test-prefix-unbound", &A, |Text| {
			Text.to_string()
		})
		.expect("first");

	assert_eq!(&*First, "alpha");

	let _ = Scan::Tree::Directory(&Dir).expect("directory");

	assert!(Scan::Cache::Bound_Root().is_none());

	let (Files, Directories, Parsed) = Scan::Cache::Counts();

	assert!(Files >= 1);

	assert!(Directories >= 1);

	assert!(Parsed >= 1);

	assert!(Scan::Cache::Invalidate_Prefix(&Dir) >= 3);

	let (_, Directories_After, Parsed_After) = Scan::Cache::Counts();

	assert_eq!(Directories_After, 0);

	assert_eq!(Parsed_After, 0);

	let Second =
		Scan::File::Parsed::<String>("scan-test-prefix-unbound", &A, |_| {
			String::from("after-prefix")
		})
		.expect("second");

	assert_eq!(&*Second, "after-prefix");

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn DirectoryIncludesHiddenFiles() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanHidden");

	let Dir = Root.join("Dir");

	std::fs::create_dir_all(&Dir).unwrap();

	std::fs::write(Dir.join(".hidden"), "h").unwrap();

	std::fs::write(Dir.join("A.txt"), "a").unwrap();

	let (SHA, Bytes) = Scan::Tree::Directory(&Dir).expect("directory");

	let mut Material = Vec::new();

	Material.extend_from_slice(b".hidden\0");

	Material.extend_from_slice(Digest::Bytes::Fn(b"h").as_bytes());

	Material.push(b'\n');

	Material.extend_from_slice(b"A.txt\0");

	Material.extend_from_slice(Digest::Bytes::Fn(b"a").as_bytes());

	Material.push(b'\n');

	assert_eq!(SHA, Digest::Bytes::Fn(&Material));

	assert_eq!(Bytes, 2);

	assert_eq!(Scan::Tree::Manifest(&Dir).expect("manifest"), Material);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CollectEvictsMultipleKindsForOneChangedFile() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanMultiKindStale");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let File = Root.join("shared.json");

	std::fs::write(&File, "v1").unwrap();

	let First_A =
		Scan::File::Parsed::<String>("scan-test-multi-kind-a", &File, |Text| {
			Text.to_string()
		})
		.expect("first a");

	assert_eq!(&*First_A, "v1");

	let First_B =
		Scan::File::Parsed::<String>("scan-test-multi-kind-b", &File, |Text| {
			Text.to_string()
		})
		.expect("first b");

	assert_eq!(&*First_B, "v1");

	std::fs::write(&File, "v2").unwrap();

	let Before = Scan::Metrics::Snapshot();

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert_eq!(Report.File_Evicted, 2);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Errors, 0);

	assert!(Scan::Metrics::Snapshot().Gc_Removed >= Before.Gc_Removed + 2);

	let New_A =
		Scan::File::Parsed::<String>("scan-test-multi-kind-a", &File, |_| {
			String::from("a-v2")
		})
		.expect("new a");

	assert_eq!(&*New_A, "a-v2");

	let New_B =
		Scan::File::Parsed::<String>("scan-test-multi-kind-b", &File, |_| {
			String::from("b-v2")
		})
		.expect("new b");

	assert_eq!(&*New_B, "b-v2");

	Scan::Cache::Clear();

	let Hit_A =
		Scan::File::Parsed::<String>("scan-test-multi-kind-a", &File, |_| {
			panic!("recomputed a must be reused from persistent cache")
		})
		.expect("hit a");

	assert_eq!(&*Hit_A, "a-v2");

	let Hit_B =
		Scan::File::Parsed::<String>("scan-test-multi-kind-b", &File, |_| {
			panic!("recomputed b must be reused from persistent cache")
		})
		.expect("hit b");

	assert_eq!(&*Hit_B, "b-v2");

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn FileReaderErrorsPreserveIoKind() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanReaderErrors");

	let Missing = Root.join("missing.txt");

	let Err(Digest_Error) = Scan::File::Digest(&Missing) else {
		panic!("missing digest must fail");
	};

	assert_eq!(Digest_Error.kind(), std::io::ErrorKind::NotFound);

	let Err(Text_Error) = Scan::File::Text(&Missing) else {
		panic!("missing text must fail");
	};

	assert_eq!(Text_Error.kind(), std::io::ErrorKind::NotFound);

	let Err(Parsed_Error) = Scan::File::Parsed::<String>(
		"scan-test-reader-errors",

		&Missing,

		|_| panic!("missing file must not parse"),
	) else {
		panic!("missing parsed must fail");
	};

	assert_eq!(Parsed_Error.kind(), std::io::ErrorKind::NotFound);

	let Invalid = Root.join("invalid.bin");

	std::fs::write(&Invalid, [0xFFu8, 0xFE]).unwrap();

	let Text_Error = Scan::File::Text(&Invalid).expect_err("invalid utf8 text");

	assert_eq!(Text_Error.kind(), std::io::ErrorKind::InvalidData);

	let Parsed_Error = Scan::File::Parsed::<String>(
		"scan-test-reader-errors",

		&Invalid,

		|_| panic!("invalid utf8 must not parse"),
	)
	.expect_err("invalid utf8 parsed");

	assert_eq!(Parsed_Error.kind(), std::io::ErrorKind::InvalidData);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn InvalidateAnyBoundEvictsParsedRecordWithoutRebinding() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanInvalidateAnyBound");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	let File = Root.join("file.txt");

	std::fs::write(&File, "alpha").unwrap();

	Scan::Cache::Bind(&Root);

	let Root_Path = Scan::Cache::Bound_Root().expect("root");

	let First = Scan::File::Parsed::<String>(
		"scan-test-invalidate-any-bound",

		&File,

		|Text| Text.to_string(),
	)
	.expect("first");

	assert_eq!(&*First, "alpha");

	assert!(Scan::Cache::Invalidate_Any(&File) >= 1);

	assert_eq!(Scan::Cache::Bound_Root(), Some(Root_Path));

	let Second = Scan::File::Parsed::<String>(
		"scan-test-invalidate-any-bound",

		&File,

		|_| String::from("after-invalidate"),
	)
	.expect("second");

	assert_eq!(&*Second, "after-invalidate");

	assert_eq!(Scan::Cache::Invalidate_Path(&Root.join("missing.txt")), 0);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn NoteWriteRootParentInvalidatesManifestAndPreservesSiblingParsed() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanRootNoteWrite");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let Written = Root.join("written.json");

	let Sibling = Root.join("sibling.json");

	std::fs::write(&Written, "written").unwrap();

	std::fs::write(&Sibling, "sibling").unwrap();

	let First_Written =
		Scan::File::Parsed::<String>("scan-test-root-note", &Written, |Text| {
			Text.to_string()
		})
		.expect("written");

	assert_eq!(&*First_Written, "written");

	let First_Sibling =
		Scan::File::Parsed::<String>("scan-test-root-note", &Sibling, |Text| {
			Text.to_string()
		})
		.expect("sibling");

	assert_eq!(&*First_Sibling, "sibling");

	let (Digest, _) = Scan::Tree::Directory(&Root).expect("root directory");

	assert!(Scan::Cache::Note_Write(&Root, &[Written.clone()]) >= 1);

	let Kept_Sibling =
		Scan::File::Parsed::<String>("scan-test-root-note", &Sibling, |_| {
			panic!("sibling parsed row must survive root parent invalidation")
		})
		.expect("kept sibling");

	assert_eq!(&*Kept_Sibling, "sibling");

	let Before_Tree = Scan::Metrics::Snapshot();

	let (After_Digest, _) =
		Scan::Tree::Directory(&Root).expect("recomputed root directory");

	assert_eq!(After_Digest, Digest);

	let After_Tree = Scan::Metrics::Snapshot();

	assert!(After_Tree.Directory_Misses > Before_Tree.Directory_Misses);

	assert!(
		After_Tree.Directory_Persisted_Misses
			> Before_Tree.Directory_Persisted_Misses
	);

	let Reparsed =
		Scan::File::Parsed::<String>("scan-test-root-note", &Written, |_| {
			String::from("written-rewritten")
		})
		.expect("reparsed written");

	assert_eq!(&*Reparsed, "written-rewritten");

	Scan::Cache::Clear();

	let Hit_Sibling =
		Scan::File::Parsed::<String>("scan-test-root-note", &Sibling, |_| {
			panic!("sibling persistent parsed row must survive")
		})
		.expect("hit sibling");

	assert_eq!(&*Hit_Sibling, "sibling");

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CollectAfterWriteRebindsAcrossWorkspaceRoots() {

	let _Guard = Lock();

	let RootA = crate::Support::Root::Fn("HostedScanCollectRootA");

	let RootB = crate::Support::Root::Fn("HostedScanCollectRootB");

	std::fs::write(RootA.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	std::fs::write(RootB.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	let A = RootA.join("a.json");

	let B = RootB.join("b.json");

	std::fs::write(&A, "alpha").unwrap();

	std::fs::write(&B, "beta").unwrap();

	Scan::Cache::Bind(&RootA);

	let First_A =
		Scan::File::Parsed::<String>("scan-test-collect-root", &A, |Text| {
			Text.to_string()
		})
		.expect("a");

	assert_eq!(&*First_A, "alpha");

	let Expected_A = Scan::Cache::Bound_Root().expect("root a");

	Scan::Cache::Bind(&RootB);

	let First_B =
		Scan::File::Parsed::<String>("scan-test-collect-root", &B, |Text| {
			Text.to_string()
		})
		.expect("b");

	assert_eq!(&*First_B, "beta");

	let Report = Scan::Cache::Collect_After_Write(&RootA);

	assert!(Report.Bound);

	assert_eq!(Scan::Cache::Bound_Root(), Some(Expected_A));

	assert_eq!(Report.File_Evicted, 0);

	assert_eq!(Report.Kept, 1);

	assert_eq!(Report.Errors, 0);

	Scan::Cache::Clear();

	let Hit_A =
		Scan::File::Parsed::<String>("scan-test-collect-root", &A, |_| {
			panic!("root A persistent row must be reused")
		})
		.expect("hit a");

	assert_eq!(&*Hit_A, "alpha");

	Scan::Cache::Bind(&RootB);

	Scan::Cache::Clear();

	let Hit_B =
		Scan::File::Parsed::<String>("scan-test-collect-root", &B, |_| {
			panic!("root B persistent row must be reused")
		})
		.expect("hit b");

	assert_eq!(&*Hit_B, "beta");

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&RootA);

	let _ = std::fs::remove_dir_all(&RootB);
}

#[test]
fn CollectUnboundCountsProcessPrunedAndLeavesGcKeptUnchanged() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanUnboundMetrics");

	let Dir = Root.join("Dir");

	std::fs::create_dir_all(&Dir).unwrap();

	let A = Dir.join("A.txt");

	let B = Dir.join("B.txt");

	std::fs::write(&A, "one").unwrap();

	std::fs::write(&B, "two").unwrap();

	let _ =
		Scan::File::Parsed::<String>("scan-test-unbound-metrics", &A, |Text| {
			Text.to_string()
		})
		.expect("parsed a");

	let _ =
		Scan::File::Parsed::<String>("scan-test-unbound-metrics", &B, |Text| {
			Text.to_string()
		})
		.expect("parsed b");

	let _ = Scan::Tree::Directory(&Dir).expect("directory");

	std::fs::write(&A, "one-plus").unwrap();

	std::fs::remove_file(&B).unwrap();

	let Before = Scan::Metrics::Snapshot();

	let Report = Scan::Cache::Collect();

	assert!(!Report.Bound);

	assert!(Report.Process_Pruned >= 5);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Errors, 0);

	let After = Scan::Metrics::Snapshot();

	assert_eq!(
		After.Gc_Removed.saturating_sub(Before.Gc_Removed),

		Report.Process_Pruned as u64
	);

	assert_eq!(After.Gc_Kept, Before.Gc_Kept);

	assert_eq!(After.Gc_Errors, Before.Gc_Errors);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CollectClassifiesMismatchedPathProducerRecords() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanPathProducerMismatch");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let File = Root.join("file.txt");

	let Dir = Root.join("dir");

	std::fs::write(&File, "x").unwrap();

	std::fs::create_dir_all(&Dir).unwrap();

	let Manager = Scan::Cache::Persistent().expect("persistent");

	let Directory_Key = Hosted::Cache::Key::Key::Of(
		Scan::Cache::Namespace,

		&format!("directory|{}", File.display()),

		Scan::Cache::Directory_Producer,

		"source",
	)
	.expect("directory key");

	Manager
		.Write(
			&Directory_Key,

			&serde_json::json!({"Bytes":0,"Manifest":"","SHA256":""}),
		)
		.expect("write directory record");

	let Parsed_Key = Hosted::Cache::Key::Key::Of(
		Scan::Cache::Namespace,

		&format!("kind|{}", Dir.display()),

		Scan::Cache::Parsed_Producer,

		"source",
	)
	.expect("parsed key");

	Manager
		.Write(&Parsed_Key, &String::from("x"))
		.expect("write parsed record");

	let Before = Scan::Metrics::Snapshot();

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert_eq!(Report.Directory_Evicted, 1);

	assert_eq!(Report.File_Evicted, 1);

	assert_eq!(Report.Invalid_Evicted, 0);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Errors, 0);

	assert!(Scan::Metrics::Snapshot().Gc_Removed >= Before.Gc_Removed + 2);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CollectCountsExpiredManagerEntriesInGcMetrics() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanExpiredManager");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let File = Root.join("file.txt");

	std::fs::write(&File, "alpha").unwrap();

	let _ = Scan::File::Parsed::<String>(
		"scan-test-expired-manager",

		&File,

		|Text| Text.to_string(),
	)
	.expect("parsed");

	let Cache_Root = Scan::Cache::Bound_Root().expect("root");

	let Entries: Vec<std::path::PathBuf> =
		Hosted::Walk::FilesAny::Fn(&Cache_Root, &[])
			.into_iter()
			.filter(|Path| {
				Path.extension().and_then(|Each| Each.to_str()) == Some("entry")
			})
			.collect();

	let mut Aged = 0usize;

	for Path in &Entries {
		let Text = std::fs::read_to_string(Path).unwrap();

		let Ok(mut Envelope) = serde_json::from_str::<serde_json::Value>(&Text)

		else {
			continue;
		};

		if Envelope.get("Namespace").and_then(|Each| Each.as_str())

			!= Some(Scan::Cache::Namespace)

		{
			continue;
		}

		Envelope["Updated"] = serde_json::json!(0);

		std::fs::write(Path, serde_json::to_string(&Envelope).unwrap())
			.unwrap();

		Aged += 1;
	}

	assert!(Aged >= 1);

	let Before = Scan::Metrics::Snapshot();

	let Report = Scan::Cache::Collect();

	assert!(Report.Bound);

	assert!(Report.Bounds.Expired >= 1);

	assert_eq!(Report.File_Evicted, 0);

	assert_eq!(Report.Directory_Evicted, 0);

	assert_eq!(Report.Invalid_Evicted, 0);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Errors, 0);

	let After = Scan::Metrics::Snapshot();

	assert!(After.Gc_Removed > Before.Gc_Removed);

	assert_eq!(After.Gc_Kept, Before.Gc_Kept);

	assert_eq!(After.Gc_Errors, Before.Gc_Errors);

	Scan::Cache::Clear();

	let Recomputed = Scan::File::Parsed::<String>(
		"scan-test-expired-manager",

		&File,

		|_| String::from("expired-recomputed"),
	)
	.expect("recomputed");

	assert_eq!(&*Recomputed, "expired-recomputed");

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn DirectoryIgnoresChangesInsideSkippedDirectories() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanSkippedChanges");

	let Dir = Root.join("Dir");

	std::fs::create_dir_all(Dir.join("Target")).unwrap();

	std::fs::write(Dir.join("A.txt"), "a").unwrap();

	std::fs::write(Dir.join("Target").join("T.txt"), "one").unwrap();

	let (First, _) = Scan::Tree::Directory(&Dir).expect("first");

	let Manifest = Scan::Tree::Manifest(&Dir).expect("manifest");

	let Before = Scan::Metrics::Snapshot();

	let (Second, _) = Scan::Tree::Directory(&Dir).expect("second");

	assert_eq!(Second, First);

	assert!(Scan::Metrics::Snapshot().Directory_Hits > Before.Directory_Hits);

	std::fs::write(Dir.join("Target").join("T.txt"), "two").unwrap();

	let Before_After = Scan::Metrics::Snapshot();

	let (Third, _) = Scan::Tree::Directory(&Dir).expect("third");

	assert_eq!(Third, First);

	assert!(
		Scan::Metrics::Snapshot().Directory_Hits > Before_After.Directory_Hits
	);

	assert_eq!(Scan::Tree::Manifest(&Dir).expect("manifest"), Manifest);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CollectKeepsValidEnvelopeWrongPayloadUntilRead() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanPayloadCollectKept");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let File = Root.join("file.txt");

	std::fs::write(&File, "alpha").unwrap();

	let First =
		Scan::File::Parsed::<String>("scan-test-payload-kept", &File, |Text| {
			Text.to_string()
		})
		.expect("first");

	assert_eq!(&*First, "alpha");

	let Cache_Root = Scan::Cache::Bound_Root().expect("root");

	let Entries: Vec<std::path::PathBuf> =
		Hosted::Walk::FilesAny::Fn(&Cache_Root, &[])
			.into_iter()
			.filter(|Path| {
				Path.extension().and_then(|Each| Each.to_str()) == Some("entry")
			})
			.collect();

	assert!(!Entries.is_empty());

	for Path in &Entries {
		let Text = std::fs::read_to_string(Path).unwrap();

		let Ok(mut Envelope) = serde_json::from_str::<serde_json::Value>(&Text)

		else {
			continue;
		};

		if Envelope.get("Namespace").and_then(|Each| Each.as_str())

			!= Some(Scan::Cache::Namespace)

		{
			continue;
		}

		Envelope["Payload"] = serde_json::json!({"Unexpected":"wrong-payload"});

		std::fs::write(Path, serde_json::to_string(&Envelope).unwrap())
			.unwrap();
	}

	Scan::Cache::Clear();

	let Before = Scan::Metrics::Snapshot();

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert_eq!(Report.Kept, 1);

	assert_eq!(Report.File_Evicted, 0);

	assert_eq!(Report.Invalid_Evicted, 0);

	assert_eq!(Report.Errors, 0);

	assert_eq!(Report.Bounds.Corrupt_Removed, 0);

	let After = Scan::Metrics::Snapshot();

	assert_eq!(After.Gc_Kept, Before.Gc_Kept + 1);

	assert_eq!(After.Gc_Removed, Before.Gc_Removed);

	assert_eq!(After.Gc_Errors, Before.Gc_Errors);

	let Before_Read = Scan::Metrics::Snapshot();

	let Healed =
		Scan::File::Parsed::<String>("scan-test-payload-kept", &File, |_| {
			String::from("healed-after-collect")
		})
		.expect("healed");

	assert_eq!(&*Healed, "healed-after-collect");

	assert!(
		Scan::Metrics::Snapshot().Parsed_Persisted_Misses
			> Before_Read.Parsed_Persisted_Misses
	);

	Scan::Cache::Clear();

	let Hit =
		Scan::File::Parsed::<String>("scan-test-payload-kept", &File, |_| {
			panic!("healed record must be reused")
		})
		.expect("hit");

	assert_eq!(&*Hit, "healed-after-collect");

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn DirectoryWithOnlySkippedFilesDigestsEmptyBytes() {

	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanOnlySkipped");

	std::fs::create_dir_all(Root.join("Target")).unwrap();

	std::fs::create_dir_all(Root.join("node_modules")).unwrap();

	std::fs::write(Root.join("Target").join("T.txt"), "one").unwrap();

	std::fs::write(Root.join("node_modules").join("N.txt"), "two").unwrap();

	let (SHA, Bytes) = Scan::Tree::Directory(&Root).expect("directory");

	assert_eq!(SHA, Digest::Bytes::Fn(b""));

	assert_eq!(Bytes, 0);

	assert_eq!(
		Scan::Tree::Manifest(&Root).expect("manifest"),

		Vec::<u8>::new()
	);

	assert_eq!(
		Scan::Tree::Glob(&Root, "**/*").expect("glob"),

		(String::new(), 0)
	);

	// Size does not prune build/cache directories, so it still sums both files.
	assert_eq!(Scan::Size::Bytes(&Root).expect("size"), 6);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn LargeFileDigestStreamsThroughBoundedChunks() {

	let Root = crate::Support::Root::Fn("HostedScanLarge");

	let File = Root.join("large.bin");

	let Bytes: Vec<u8> =
		(0..200_000usize).map(|Index| ((Index * 31) % 251) as u8).collect();

	std::fs::write(&File, &Bytes).unwrap();

	let Expected = Digest::Bytes::Fn(&Bytes);

	let (SHA, Size) = Scan::File::Digest(&File).expect("large digest");

	assert_eq!(SHA, Expected);

	assert_eq!(Size, Bytes.len() as u64);

	assert_eq!(
		Digest::Stream::Read(&File).expect("stream read"),

		(Expected.clone(), Bytes.len() as u64)
	);

	assert_eq!(Digest::File::Fn(&File).expect("digest file"), Expected);

	let Empty = Root.join("empty.bin");

	std::fs::write(&Empty, b"").unwrap();

	assert_eq!(
		Scan::File::Digest(&Empty).expect("empty digest"),

		(Digest::Bytes::Fn(b""), 0)
	);

	assert_eq!(
		Digest::Stream::Read(&Empty).expect("empty stream read"),

		(Digest::Bytes::Fn(b""), 0)
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn LargeTreeManifestMatchesCanonicalRowsAndStreamsBoundedFiles() {

	let Root = crate::Support::Root::Fn("HostedScanTreeLarge");

	let Dir = Root.join("tree");

	std::fs::create_dir_all(Dir.join("Sub")).unwrap();

	let First: Vec<u8> =
		(0..200_000usize).map(|Index| ((Index * 7) % 251) as u8).collect();

	let Second: Vec<u8> =
		(0..150_000usize).map(|Index| ((Index * 13) % 253) as u8).collect();

	std::fs::write(Dir.join("A.bin"), &First).unwrap();

	std::fs::write(Dir.join("Sub/B.bin"), &Second).unwrap();

	let mut Material = Vec::new();

	Material.extend_from_slice(b"A.bin\0");

	Material.extend_from_slice(Digest::Bytes::Fn(&First).as_bytes());

	Material.push(b'\n');

	Material.extend_from_slice(b"Sub/B.bin\0");

	Material.extend_from_slice(Digest::Bytes::Fn(&Second).as_bytes());

	Material.push(b'\n');

	let Expected = Digest::Bytes::Fn(&Material);

	let (SHA, Bytes) = Scan::Tree::Directory(&Dir).expect("large tree");

	assert_eq!(SHA, Expected);

	assert_eq!(Bytes, (First.len() + Second.len()) as u64);

	assert_eq!(Scan::Tree::Manifest(&Dir).expect("large manifest"), Material);

	assert_eq!(
		Digest::Tree::Directory(&Dir).expect("digest tree"),

		(Expected, (First.len() + Second.len()) as u64)
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn LargeFileDigestCacheInvalidatesAndStreamErrorIsReported() {

	let Root = crate::Support::Root::Fn("HostedScanLargeCache");

	let File = Root.join("large-cache.bin");

	let mut Bytes: Vec<u8> =
		(0..200_000usize).map(|Index| ((Index * 23) % 251) as u8).collect();

	std::fs::write(&File, &Bytes).unwrap();

	let (First, Size) = Scan::File::Digest(&File).expect("first digest");

	assert_eq!(First, Digest::Bytes::Fn(&Bytes));

	assert_eq!(Size, Bytes.len() as u64);

	let (Cached, _) = Scan::File::Digest(&File).expect("cached digest");

	assert_eq!(Cached, First);

	Bytes.push(0x01);

	std::fs::write(&File, &Bytes).unwrap();

	let (Changed, _) = Scan::File::Digest(&File).expect("changed digest");

	assert_eq!(Changed, Digest::Bytes::Fn(&Bytes));

	assert_ne!(Changed, First);

	assert!(Digest::Stream::Read(&Root.join("missing-large.bin")).is_err());

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{Digest, Scan};
