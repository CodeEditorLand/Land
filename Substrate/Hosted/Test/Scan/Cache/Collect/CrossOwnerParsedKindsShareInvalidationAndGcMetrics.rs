//! # Hosted::Test::Scan::Cache::Collect::CrossOwnerParsedKindsShareInvalidationAndGcMetrics: cross-owner parsed kinds share invalidation and GC metrics
//!
//! ## Contract
//!
//! - Parsed metadata for multiple owner kinds MUST share the cache and process
//!   hits, count writes, and make `Scan::Cache::Collect_After_Write` evict
//!   stale rows for changed or removed files while keeping untouched owner
//!   rows; `Note_Write` and `Invalidate_Any` MUST evict both process and
//!   persistent rows so reparsing persists.
//! - After `Scan::Cache::Clear`, fresh persisted rows MUST be reused;
//!   corrupting every persisted slot MUST make a new parse write heal its row,
//!   and collection MUST remove corrupt rows with `Gc_Runs`, `Gc_Removed` and
//!   `Gc_Kept` metrics and no errors; `Metrics::Line` MUST include parsed and
//!   GC fields.

/// Cross-owner parsed kinds share caching, invalidation, corruption healing
/// and GC metrics.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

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

use Hosted::Scan;
