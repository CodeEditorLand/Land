//! # LibraryStore::Test::Cache::Shard_Metrics: per-shard fact-cache metrics
//!
//! ## Contract
//!
//! - Per-shard compaction records compacted/skipped/reclaimed verdicts under
//!   `fact-cache/<shard>`: a shard that compacts increments `Compactions` and
//!   `Compaction_Reclaimed_Bytes`, while non-candidate existing shards
//!   increment `Compaction_Skipped` without a global scheduler evaluation.
//! - Per-shard garbage collection records `Garbage_Removed` and
//!   `Garbage_Errors`; an unopenable shard records its error and
//!   `Corruption_Isolated` while the other shard still removes its orphan.
//! - Legacy migration records per-shard `Migration_Migrated` / `Migration_Kept`
//!   / `Migration_Undecodable` and rollback records `Migration_Rolled_Back`;
//!   the same totals are added to the shared aggregate snapshot.
//!
//! ## Limits
//!
//! - Metrics are process-local and shared with other tests in this binary;
//!   assertions use monotonic before/after deltas, never absolute totals.

fn Configuration(
	Directory: PathBuf,
) -> Configuration::FactScanConfigurationRow {
	Configuration::FactScanConfigurationRow {
		Enabled: true,

		Directory,

		Max_Bytes: 0,

		Batch_Records: 1_000,

		Batch_Bytes: 0,

		Version: String::from("store-factscan-test/1"),

		Threads: 0,
	}
}

fn Envelope(
	Relative: &str,

	Key: &str,

	Version: &str,

	Payload: &[u8],
) -> LibraryStore::Cache::FactScan::Record::Envelope {
	LibraryStore::Cache::FactScan::Record::Envelope {
		Schema: Hosted::FactScan::Schema.to_string(),

		Key: Key.to_string(),

		Version: Version.to_string(),

		Relative: Relative.to_string(),

		Content_SHA256: String::from("content-sha"),

		Kinds_SHA256: String::new(),

		Enums_SHA256: String::new(),

		Payload: Payload.to_vec(),
	}
}

fn Shard_Label(Shard: Shard::FactScanShard) -> String {
	format!("fact-cache/{}", Shard.Name())
}

fn Shard_Snapshot(
	Shard: Shard::FactScanShard,
) -> Hosted::Cache::Metrics::Shard_Snapshot {
	let Label = Shard_Label(Shard);

	Hosted::Cache::Metrics::Shards()
		.into_iter()
		.find(|Each| Each.Label == Label)
		.unwrap_or_default()
}

fn Global() -> Hosted::Cache::Metrics::Snapshot {
	Hosted::Cache::Metrics::Shared().Snapshot()
}

#[test]
fn Compaction_And_Garbage_Metrics_Are_Per_Shard() {
	let Root = TestSupport::Scratch::Dir::Fn("store-factscan", "shard-metrics");

	let mut Config = Configuration(Root.join("compact"));

	Config.Max_Bytes = 10 * 1024 * 1024;

	let Clock = Hosted::Time::Manual_Clock::Manual_Clock::New(1_700_000_000_000);

	{
		let Session = Shard::Session::Open(&Config).expect("opens");

		for Index in 0..40 {
			assert_eq!(
				Session.Write(&Envelope(
					&format!("src/vs/base/common/f{Index:02}.ts"),
					&format!("base-{Index:02}"),
					"old-version",
					&vec![b'x'; 64 * 1024],
				)),
				Ok(true)
			);
		}

		assert_eq!(
			Session.Write(&Envelope(
				"src/vs/editor/common/e.ts",
				"editor-0",
				"store-factscan-test/1",
				b"editor"
			)),
			Ok(true)
		);

		assert_eq!(Session.Flush(), Ok(41));
	}

	{
		let Session = Shard::Session::Open(&Config).expect("reopens");

		let Removed =
			Session.Prune_Each(Config.Max_Bytes, &Clock).expect("prunes");

		assert_eq!(Removed.get(&Shard::FactScanShard::Base).copied(), Some(40));
	}

	let Base_Before = Shard_Snapshot(Shard::FactScanShard::Base);

	let Editor_Before = Shard_Snapshot(Shard::FactScanShard::Editor);

	let Global_Before = Global();

	let Mutated: BBTreeSet<Shard::FactScanShard> =
		[Shard::FactScanShard::Base].into_iter().collect();

	let _ = Shard::Compact::Fn(&Config, &Mutated).expect("compacts");

	let Base_After = Shard_Snapshot(Shard::FactScanShard::Base);

	let Editor_After = Shard_Snapshot(Shard::FactScanShard::Editor);

	let Global_After = Global();

	assert!(
		Base_After.Compactions >= Base_Before.Compactions + 1,
		"base compacted: {} -> {}",
		Base_Before.Compactions,
		Base_After.Compactions
	);

	assert!(
		Base_After.Compaction_Reclaimed_Bytes
			>= Base_Before.Compaction_Reclaimed_Bytes + 1
	);

	assert!(
		Base_After.Compaction_Evaluations
			>= Base_Before.Compaction_Evaluations + 1
	);

	assert!(
		Editor_After.Compaction_Skipped >= Editor_Before.Compaction_Skipped + 1,
		"editor skipped as non-candidate"
	);

	assert!(Global_After.Compactions >= Global_Before.Compactions + 1);

	// Garbage collection metrics: one orphan removed from Base.
	let Gc_Config = Configuration(Root.join("gc"));

	{
		let Session = Shard::Session::Open(&Gc_Config).expect("opens");

		assert_eq!(
			Session.Write(&Envelope(
				"src/vs/base/common/orphan.ts",
				"orphan-base",
				"store-factscan-test/1",
				b"orphan"
			)),
			Ok(true)
		);

		assert_eq!(Session.Flush(), Ok(1));
	}

	let Gc_Base_Before = Shard_Snapshot(Shard::FactScanShard::Base);

	let Gc_Global_Before = Global();

	let mut Keep: BBTreeMap<Shard::FactScanShard, BBTreeSet<String>> =
		BBTreeMap::new();

	let mut Base_Keep = BBTreeSet::new();

	Base_Keep.insert(String::from("some-live-key"));

	Keep.insert(Shard::FactScanShard::Base, Base_Keep);

	assert_eq!(Shard::Garbage_Collect::Fn(&Gc_Config, &Keep, 0), Ok(1));

	let Gc_Base_After = Shard_Snapshot(Shard::FactScanShard::Base);

	let Gc_Global_After = Global();

	assert!(
		Gc_Base_After.Garbage_Removed >= Gc_Base_Before.Garbage_Removed + 1
	);

	assert!(
		Gc_Global_After.Garbage_Removed >= Gc_Global_Before.Garbage_Removed + 1
	);

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn Migration_And_Rollback_Metrics_Are_Per_Shard() {
	let Root = TestSupport::Scratch::Dir::Fn(
		"store-factscan",
		"shard-migration-metrics",
	);

	let Config = Configuration(Root.join("migrate"));

	let Legacy_Path = LibraryStore::Cache::FactScan::Path::Fn(&Config);

	let Seed = || {
		let Session = LibraryStore::Cache::FactScan::Session::Open(&Config)
			.expect("legacy opens");

		assert_eq!(
			Session.Write(&Envelope(
				"src/vs/base/common/a.ts",
				"legacy-base",
				"store-factscan-test/1",
				b"base"
			)),
			Ok(true)
		);

		assert_eq!(
			Session.Write(&Envelope(
				"src/vs/editor/common/b.ts",
				"legacy-editor",
				"store-factscan-test/1",
				b"editor"
			)),
			Ok(true)
		);

		assert_eq!(Session.Write_Raw("legacy-raw", b"not-a-record"), Ok(true));

		assert_eq!(Session.Flush(), Ok(3));
	};

	Seed();

	let Base_Before = Shard_Snapshot(Shard::FactScanShard::Base);

	let Editor_Before = Shard_Snapshot(Shard::FactScanShard::Editor);

	let Other_Before = Shard_Snapshot(Shard::FactScanShard::Other);

	let Global_Before = Global();

	assert_eq!(Shard::Migrate::Fn(&Config), Ok(3));

	let Base_After = Shard_Snapshot(Shard::FactScanShard::Base);

	let Editor_After = Shard_Snapshot(Shard::FactScanShard::Editor);

	let Other_After = Shard_Snapshot(Shard::FactScanShard::Other);

	let Global_After = Global();

	assert!(
		Base_After.Migration_Migrated >= Base_Before.Migration_Migrated + 1
	);

	assert!(
		Editor_After.Migration_Migrated >= Editor_Before.Migration_Migrated + 1
	);

	assert!(
		Other_After.Migration_Migrated >= Other_Before.Migration_Migrated + 1
	);

	assert!(
		Other_After.Migration_Undecodable
			>= Other_Before.Migration_Undecodable + 1
	);

	assert!(
		Global_After.Migration_Migrated >= Global_Before.Migration_Migrated + 3
	);

	assert!(
		Global_After.Migration_Undecodable
			>= Global_Before.Migration_Undecodable + 1
	);

	// Idempotent retry: identical records are kept, not migrated again.
	Seed();

	let Kept_Before = Shard_Snapshot(Shard::FactScanShard::Base);

	let Kept_Global_Before = Global();

	assert_eq!(Shard::Migrate::Fn(&Config), Ok(3));

	let Kept_After = Shard_Snapshot(Shard::FactScanShard::Base);

	let Kept_Global_After = Global();

	assert!(Kept_After.Migration_Kept >= Kept_Before.Migration_Kept + 1);

	assert!(
		Kept_Global_After.Migration_Kept
			>= Kept_Global_Before.Migration_Kept + 3
	);

	// Rollback: Base shard path is a directory, so opening it fails after
	// Editor was created; Editor is removed and counted rolled back.
	let Rollback_Config = Configuration(Root.join("rollback"));

	let Rollback_Base_Path =
		Shard::Path::Fn(&Rollback_Config, Shard::FactScanShard::Base);

	std::fs::create_dir_all(&Rollback_Base_Path).expect("base path directory");

	{
		let Session =
			LibraryStore::Cache::FactScan::Session::Open(&Rollback_Config)
				.expect("legacy opens");

		assert_eq!(
			Session.Write(&Envelope(
				"src/vs/editor/common/a.ts",
				"a-editor",
				"store-factscan-test/1",
				b"editor"
			)),
			Ok(true)
		);

		assert_eq!(
			Session.Write(&Envelope(
				"src/vs/base/common/z.ts",
				"z-base",
				"store-factscan-test/1",
				b"base"
			)),
			Ok(true)
		);

		assert_eq!(Session.Flush(), Ok(2));
	}

	let Rollback_Editor_Before = Shard_Snapshot(Shard::FactScanShard::Editor);

	let Rollback_Global_Before = Global();

	assert!(Shard::Migrate::Fn(&Rollback_Config).is_err());

	assert!(
		LibraryStore::Cache::FactScan::Path::Fn(&Rollback_Config).is_file(),
		"failed migration leaves the legacy database"
	);

	assert!(
		!Shard::Path::Fn(&Rollback_Config, Shard::FactScanShard::Editor)
			.is_file(),
		"new Editor shard was rolled back"
	);

	let Rollback_Editor_After = Shard_Snapshot(Shard::FactScanShard::Editor);

	let Rollback_Global_After = Global();

	assert!(
		Rollback_Editor_After.Migration_Rolled_Back
			>= Rollback_Editor_Before.Migration_Rolled_Back + 1
	);

	assert!(
		Rollback_Global_After.Migration_Rolled_Back
			>= Rollback_Global_Before.Migration_Rolled_Back + 1
	);

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn Corruption_Isolation_Metrics_Are_Per_Shard() {
	let Root = TestSupport::Scratch::Dir::Fn(
		"store-factscan",
		"shard-isolation-metrics",
	);

	let Config = Configuration(Root.join("isolation"));

	{
		let Session = Shard::Session::Open(&Config).expect("opens");

		assert_eq!(
			Session.Write(&Envelope(
				"src/vs/base/common/orphan.ts",
				"orphan-base",
				"store-factscan-test/1",
				b"orphan"
			)),
			Ok(true)
		);

		assert_eq!(Session.Flush(), Ok(1));
	}

	let Editor_Path = Shard::Path::Fn(&Config, Shard::FactScanShard::Editor);

	std::fs::write(&Editor_Path, b"not a redb database")
		.expect("corrupt editor");

	let Base_Before = Shard_Snapshot(Shard::FactScanShard::Base);

	let Editor_Before = Shard_Snapshot(Shard::FactScanShard::Editor);

	let Global_Before = Global();

	let mut Keep: BBTreeMap<Shard::FactScanShard, BBTreeSet<String>> =
		BBTreeMap::new();

	let mut Base_Keep = BBTreeSet::new();

	Base_Keep.insert(String::from("some-live-key"));

	Keep.insert(Shard::FactScanShard::Base, Base_Keep);

	let mut Editor_Keep = BBTreeSet::new();

	Editor_Keep.insert(String::from("some-live-key"));

	Keep.insert(Shard::FactScanShard::Editor, Editor_Keep);

	assert!(Shard::Garbage_Collect::Fn(&Config, &Keep, 0).is_err());

	let Base_After = Shard_Snapshot(Shard::FactScanShard::Base);

	let Editor_After = Shard_Snapshot(Shard::FactScanShard::Editor);

	let Global_After = Global();

	assert!(Base_After.Garbage_Removed >= Base_Before.Garbage_Removed + 1);

	assert!(Editor_After.Garbage_Errors >= Editor_Before.Garbage_Errors + 1);

	assert!(
		Editor_After.Corruption_Isolated
			>= Editor_Before.Corruption_Isolated + 1
	);

	assert!(
		Global_After.Corruption_Isolated
			>= Global_Before.Corruption_Isolated + 1
	);

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn Prune_And_Clear_Isolate_Corrupt_Shards() {
	let Root = TestSupport::Scratch::Dir::Fn(
		"store-factscan",
		"shard-prune-isolation",
	);

	let mut Config = Configuration(Root.join("cache"));

	Config.Max_Bytes = 10 * 1024 * 1024;

	let Clock = Hosted::Time::Manual_Clock::Manual_Clock::New(1_700_000_000_000);

	{
		let Session = Shard::Session::Open(&Config).expect("opens");

		assert_eq!(
			Session.Write(&Envelope(
				"src/vs/base/common/a.ts",
				"base-stale",
				"old-version",
				&vec![b'x'; 64 * 1024],
			)),
			Ok(true)
		);

		assert_eq!(
			Session.Write(&Envelope(
				"src/vs/editor/common/b.ts",
				"editor-live",
				"store-factscan-test/1",
				b"editor"
			)),
			Ok(true)
		);

		assert_eq!(Session.Flush(), Ok(2));
	}

	let Platform_Path =
		Shard::Path::Fn(&Config, Shard::FactScanShard::Platform);

	std::fs::write(&Platform_Path, b"not a redb database")
		.expect("corrupt platform");

	// Advisory open skips the corrupt shard, records it isolated, and keeps
	// the other shards readable/writable.
	let Advisory_Before = Shard_Snapshot(Shard::FactScanShard::Platform);

	let Advisory = Shard::Session::Open_Advisory(&Config)
		.expect("advisory skips corrupt shard");

	assert!(Advisory.Is_Writable());

	assert!(
		Advisory.Read("src/vs/editor/common/b.ts", "editor-live").is_some()
	);

	drop(Advisory);

	let Advisory_After = Shard_Snapshot(Shard::FactScanShard::Platform);

	assert!(
		Advisory_After.Corruption_Isolated
			>= Advisory_Before.Corruption_Isolated + 1
	);

	// Compaction isolates a corrupt shard candidate and records its failed
	// verdict plus isolation metric.
	let Compact_Platform_Before =
		Shard_Snapshot(Shard::FactScanShard::Platform);

	let Corrupt_Mutated: BBTreeSet<Shard::FactScanShard> =
		[Shard::FactScanShard::Platform].into_iter().collect();

	assert!(Shard::Compact::Fn(&Config, &Corrupt_Mutated).is_err());

	let Compact_Platform_After = Shard_Snapshot(Shard::FactScanShard::Platform);

	assert!(
		Compact_Platform_After.Compaction_Failed
			>= Compact_Platform_Before.Compaction_Failed + 1
	);

	assert!(
		Compact_Platform_After.Corruption_Isolated
			>= Compact_Platform_Before.Corruption_Isolated + 1
	);

	let Platform_Before = Shard_Snapshot(Shard::FactScanShard::Platform);

	let Global_Before = Global();

	assert!(Shard::Prune::Fn(&Config, &Clock).is_err());

	let Platform_After = Shard_Snapshot(Shard::FactScanShard::Platform);

	let Global_After = Global();

	assert!(
		Platform_After.Corruption_Isolated
			>= Platform_Before.Corruption_Isolated + 1
	);

	assert!(
		Global_After.Corruption_Isolated
			>= Global_Before.Corruption_Isolated + 1
	);

	assert_eq!(
		LibraryStore::Cache::FactScan::Count::Fn(&Shard::Configuration::Fn(
			&Config,
			Shard::FactScanShard::Base
		)),
		Ok(0),
		"Base stale record pruned despite corrupt Platform shard"
	);

	assert_eq!(
		LibraryStore::Cache::FactScan::Count::Fn(&Shard::Configuration::Fn(
			&Config,
			Shard::FactScanShard::Editor
		)),
		Ok(1),
		"Editor live record kept"
	);

	let Clear_Platform_Before = Shard_Snapshot(Shard::FactScanShard::Platform);

	let Clear_Global_Before = Global();

	assert!(Shard::Clear::Fn(&Config, &Clock).is_err());

	let Clear_Platform_After = Shard_Snapshot(Shard::FactScanShard::Platform);

	let Clear_Global_After = Global();

	assert!(
		Clear_Platform_After.Corruption_Isolated
			>= Clear_Platform_Before.Corruption_Isolated + 1
	);

	assert!(
		Clear_Global_After.Corruption_Isolated
			>= Clear_Global_Before.Corruption_Isolated + 1
	);

	assert_eq!(
		LibraryStore::Cache::FactScan::Count::Fn(&Shard::Configuration::Fn(
			&Config,
			Shard::FactScanShard::Editor
		)),
		Ok(0),
		"Editor cleared despite corrupt Platform shard"
	);

	TestSupport::Scratch::Clean::Fn(&Root);
}

use std::path::PathBuf;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Hosted::FactScan::Configuration;
use LibraryStore::Cache::FactScan::Shard;
