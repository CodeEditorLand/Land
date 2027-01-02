//! # Hosted::Test::Scan::Cache::Collect::CollectEvictsStaleEntriesHealsCorruptionAndInvalidatesCrossOwnerInputs: collection evicts stale rows, heals corruption and honors cross-owner invalidation
//!
//! ## Contract
//!
//! - `Scan::Cache::Collect` MUST report a bound pass, evict stale parsed rows
//!   for changed or removed files and stale directory manifests for changed
//!   trees, keep untouched rows, and account for evictions in `Gc_Runs` and
//!   `Gc_Removed` metrics.
//! - `Scan::Cache::{Invalidate_Prefix, Invalidate_Path, Note_Write}` MUST drop
//!   the named path or subtree and parent manifest record, and corrupt
//!   persisted entries MUST be removed by collection after a read recomputes
//!   and heals its record.

/// Collection evicts stale rows, invalidation drops named cross-owner inputs
/// and corruption heals on read.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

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

use Hosted::Scan;
