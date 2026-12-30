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

static TEST_LOCK:std::sync::Mutex<()> = std::sync::Mutex::new(());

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

	let Expected = |Rows:&[(&str, &str)]| -> (String, u64, Vec<u8>) {
		let mut Sorted = Rows.to_vec();

		Sorted.sort_by(|Left, Right| Left.0.cmp(Right.0));

		let mut Manifest:Vec<u8> = Vec::new();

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
		Scan::Metrics::Snapshot().Directory_Persisted_Hits
			> Before_Persistent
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

	let Rust = Scan::Files::Try(
		&Root,
		&Scan::Options::Struct {
			Extensions:&["rs"],
			Skip_Directories:&["Test"],
			Follow_Links:true,
			Refuse_Errors:true,
			..Scan::Options::Struct::default()
		},
	)
	.expect("rust scan");

	assert_eq!(Rust, vec![Root.join("B.rs"), Root.join("Sub").join("D.rs")]);

	let TypeScript = Scan::Files::Fn(
		&Root,
		&Scan::Options::Struct {
			Suffixes:&[".ts"],
			Skip_Directories:&["Test"],
			Skip_File:Some(&|Name| Name.contains(".test.")),
			Follow_Links:true,
			..Scan::Options::Struct::default()
		},
	);

	assert_eq!(TypeScript, vec![Root.join("A.ts")]);

	assert!(
		Scan::Files::Try(
			&Root.join("missing"),
			&Scan::Options::Struct {
				Refuse_Errors:true,
				..Scan::Options::Struct::default()
			},
		)
		.is_err()
	);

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

	let Other_First =
		Scan::File::Parsed::<usize>("scan-test-persist-other", &Other, |Text| {
			Text.len()
		})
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

		let Parsed = Scan::File::Parsed::<String>(
			"scan-test-config",
			Path,
			|Source| Source.to_string(),
		)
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
	let Kept = Scan::File::Parsed::<String>(
		"scan-test-config",
		&Ownership,
		|_| panic!("kept parsed metadata must be reused"),
	)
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

	let _ = Scan::File::Parsed::<String>(
		"scan-test-config",
		&Model,
		|Source| Source.to_string(),
	)
	.expect("template parse");

	assert!(Scan::Cache::Invalidate_Prefix(&Templates) >= 1);

	let Reparsed = Scan::File::Parsed::<String>(
		"scan-test-config",
		&Model,
		|Source| format!("{Source}-reparsed"),
	)
	.expect("reparsed template");

	assert_eq!(&*Reparsed, "template-model-v1-reparsed");

	assert!(Scan::Cache::Invalidate_Path(&Ownership) >= 1);

	let Invalidated = Scan::File::Parsed::<String>(
		"scan-test-config",
		&Ownership,
		|_| String::from("invalidated"),
	)
	.expect("invalidated");

	assert_eq!(&*Invalidated, "invalidated");

	// Writer hook: Note_Write drops the written path and its parent directory
	// records so the next read re-parses instead of serving a stale row.
	assert!(Scan::Cache::Note_Write(&Root, &[Topology.clone()]) >= 1);

	let Rewritten = Scan::File::Parsed::<String>(
		"scan-test-config",
		&Topology,
		|_| String::from("rewritten"),
	)
	.expect("note write");

	assert_eq!(&*Rewritten, "rewritten");

	// Corruption healing: corrupt every persisted scan entry; a read misses
	// and recomputes/writes the healed record, and collection removes the rest.
	let Cache_Root = Scan::Cache::Bound_Root().expect("bound cache root");

	let Entries:Vec<std::path::PathBuf> =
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

	let Healed_Hit = Scan::File::Parsed::<String>(
		"scan-test-config",
		&Ownership,
		|_| panic!("healed record must be reused"),
	)
	.expect("healed hit");

	assert_eq!(&*Healed_Hit, "ownership-v1");

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn InvalidateAnyBindsWorkspaceAndEvictsPersistentRecords() {
	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanInvalidateAny");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();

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

	let Second = Scan::File::Parsed::<String>(
		"scan-test-invalidate-any",
		&File,
		|_| String::from("after-invalidate"),
	)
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

	let Entries:Vec<std::path::PathBuf> = Hosted::Walk::FilesAny::Fn(&Cache_Root, &[])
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

	let Healed_A = Scan::File::Parsed::<String>(
		"scan-test-integrity",
		&A,
		|Text| Text.to_string(),
	)
	.expect("healed a");

	assert_eq!(&*Healed_A, "alpha");

	let Healed_B = Scan::File::Parsed::<String>(
		"scan-test-integrity",
		&B,
		|Text| Text.to_string(),
	)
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

	// Modified file: Collect_After_Write evicts stale parsed and directory rows.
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

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();

	let File = Root.join("source.rs");

	std::fs::write(&File, "alpha").unwrap();

	// No explicit Bind: Parsed resolves the workspace root and binds itself.
	let First = Scan::File::Parsed::<String>("scan-test-autobind", &File, |Text| {
		Text.to_string()
	})
	.expect("first");

	assert_eq!(&*First, "alpha");

	assert!(Scan::Cache::Bound_Root().is_some());

	Scan::Cache::Clear();

	let Cached = Scan::File::Parsed::<String>(
		"scan-test-autobind",
		&File,
		|_| panic!("auto-bound persistent parsed metadata must be reused"),
	)
	.expect("cached");

	assert_eq!(&*Cached, "alpha");

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CrossOwnerParsedKindsShareInvalidationAndGcMetrics() {
	let _Guard = Lock();

	let Root = crate::Support::Root::Fn("HostedScanCrossOwner");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();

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
		let First = Scan::File::Parsed::<String>(Kind, Path, |Text| {
			Text.to_string()
		})
		.expect("first parse");

		assert_eq!(&*First, Expected);
	}

	let Before = Scan::Metrics::Snapshot();

	let Cached = Scan::File::Parsed::<String>(
		"common-asset-graph",
		&Graph,
		|_| panic!("unchanged parsed metadata must come from the cache"),
	)
	.expect("cached parse");

	assert_eq!(&*Cached, "graph-v1");

	assert!(Scan::Metrics::Snapshot().Parsed_Hits > Before.Parsed_Hits);

	// One file changes and another vanishes: both stale parsed rows are evicted,
	// while the untouched Tauri and global-API rows stay kept.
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
	let Reparsed_Graph = Scan::File::Parsed::<String>(
		"common-asset-graph",
		&Graph,
		|_| String::from("graph-v2"),
	)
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

	let Reparsed_Global = Scan::File::Parsed::<String>(
		"tauri-global-api-json",
		&Global,
		|_| String::from("global-reparsed"),
	)
	.expect("reparsed global");

	assert_eq!(&*Reparsed_Global, "global-reparsed");

	let Before_Cold = Scan::Metrics::Snapshot();

	// Fresh persistent rows for the changed/reparsed files survive a cold
	// process cache and are reused without rerunning the parser.
	Scan::Cache::Clear();

	let Persistent_Graph = Scan::File::Parsed::<String>(
		"common-asset-graph",
		&Graph,
		|_| panic!("changed file persistent row must be reused"),
	)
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
		assert!(Line.contains(Field), "metrics line is missing {Field}: {Line}");
	}

	// Corrupt every persisted slot; a new parsed kind recomputes and heals its
	// row, and collection removes the remaining corrupt rows with GC metrics.
	let Cache_Root = Scan::Cache::Bound_Root().expect("root");

	let Entries:Vec<std::path::PathBuf> = Hosted::Walk::FilesAny::Fn(&Cache_Root, &[])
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

	let Healed = Scan::File::Parsed::<String>(
		"common-asset-graph",
		&Graph,
		|_| String::from("graph-healed"),
	)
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

	let Healed_Hit = Scan::File::Parsed::<String>(
		"common-asset-graph",
		&Graph,
		|_| panic!("healed parsed row must be reused"),
	)
	.expect("healed hit");

	assert_eq!(&*Healed_Hit, "graph-healed");

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn LargeFileDigestStreamsThroughBoundedChunks() {
	let Root = crate::Support::Root::Fn("HostedScanLarge");

	let File = Root.join("large.bin");

	let Bytes:Vec<u8> =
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

use Hosted::{Digest, Scan};
