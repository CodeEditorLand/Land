//! # LibraryStore::Test::Cache::Compact_Skips_No_Op: the cache scheduler skips a no-op compaction and names why
//!
//! ## Contract
//!
//! - A small cache database with no meaningful reclaimable free pages is
//!   skipped by `Cache::FactScan::Compact::Fn` (`Ok(false)`), leaves the file
//!   unchanged and records `Compacted=false` with a threshold or no-reclaimable
//!   reason in `Derived::Compact::Metrics::Last`.
//! - An absent cache database remains absent and returns `Ok(false)` with
//!   reason `Absent`.
//! - A stateless prune that frees only below-threshold pages leaves the file
//!   unchanged, removes every record and records the scheduler skip reason, so
//!   the freed pages stay in-file for redb reuse.
//!
//! ## Limits
//!
//! - Scratch cache only; metrics assertions use the per-path last outcome,
//!   never global counter totals.

const Payload_Bytes: usize = 256;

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

fn Envelope(Key: &str) -> LibraryStore::Cache::FactScan::Record::Envelope {
	LibraryStore::Cache::FactScan::Record::Envelope {
		Schema: Hosted::FactScan::Schema.to_string(),

		Key: Key.to_string(),

		Version: String::from("store-factscan-test/1"),

		Relative: String::from("vs/a.ts"),

		Content_SHA256: String::from("content-sha"),

		Kinds_SHA256: String::from("kinds-sha"),

		Enums_SHA256: String::from("enums-sha"),

		Payload: vec![b'x'; Payload_Bytes],
	}
}

fn Bytes(Path: &Path) -> u64 {
	std::fs::metadata(Path).map(|Each| Each.len()).unwrap_or(0)
}

#[test]
fn Fn() {
	let Root = TestSupport::Scratch::Dir::Fn("store-factscan", "compact-skip");

	let Cache = Root.join("cache");

	let Config = Configuration(Cache.clone());

	let Path = LibraryStore::Cache::FactScan::Path::Fn(&Config);

	let Clock = Hosted::Time::Manual_Clock::Manual_Clock::New(1_700_000_000_000);

	// 1. An absent cache database stays absent and records its absent verdict.
	let Missing = Configuration(Root.join("missing"));

	assert_eq!(LibraryStore::Cache::FactScan::Compact::Fn(&Missing), Ok(false));

	assert!(!Missing.Directory.exists());

	let Missing_Path = LibraryStore::Cache::FactScan::Path::Fn(&Missing);

	let Missing_Outcome =
		LibraryStore::Derived::Compact::Metrics::Last(&Missing_Path)
			.expect("absent cache outcome recorded");

	assert_eq!(
		Missing_Outcome.Reason,
		LibraryStore::Derived::Compact::Decision::Reason::Absent
	);

	assert!(!Missing_Outcome.Compacted);

	// 2. A small cache with no meaningful free pages is not compacted.
	{
		let Session = LibraryStore::Cache::FactScan::Session::Open(&Config)
			.expect("opens");

		for Index in 0..4 {
			assert_eq!(
				Session.Write(&Envelope(&format!("small-{Index}"))),
				Ok(true)
			);
		}

		assert_eq!(Session.Flush(), Ok(4));
	}

	let Before = Bytes(&Path);

	assert_eq!(LibraryStore::Cache::FactScan::Compact::Fn(&Config), Ok(false));

	assert_eq!(Bytes(&Path), Before);

	let Outcome = LibraryStore::Derived::Compact::Metrics::Last(&Path)
		.expect("skip outcome recorded");

	assert!(!Outcome.Compacted);

	assert_eq!(Outcome.Reclaimed_Bytes, 0);

	assert_eq!(Outcome.Label, "fact-cache");

	assert!(matches!(
		Outcome.Reason,

		LibraryStore::Derived::Compact::Decision::Reason::Nothing_Reclaimable
			| LibraryStore::Derived::Compact::Decision::Reason::Below_Reclaimable_Threshold
	));

	// 3. Removing only below-threshold pages keeps them in-file for reuse.
	let mut Tiny = Config.clone();

	Tiny.Max_Bytes = 1;

	assert_eq!(LibraryStore::Cache::FactScan::Prune::Fn(&Tiny, &Clock), Ok(4));

	assert_eq!(LibraryStore::Cache::FactScan::Count::Fn(&Config), Ok(0));

	assert!(Bytes(&Path) <= Before);

	let Pruned_Outcome = LibraryStore::Derived::Compact::Metrics::Last(&Path)
		.expect("prune skip outcome recorded");

	assert!(!Pruned_Outcome.Compacted);

	assert_eq!(Pruned_Outcome.Reclaimed_Bytes, 0);

	assert!(matches!(
		Pruned_Outcome.Reason,

		LibraryStore::Derived::Compact::Decision::Reason::Nothing_Reclaimable
			| LibraryStore::Derived::Compact::Decision::Reason::Below_Reclaimable_Threshold
	));

	TestSupport::Scratch::Clean::Fn(&Root);
}

use std::path::{Path, PathBuf};

use Hosted::FactScan::Configuration;
