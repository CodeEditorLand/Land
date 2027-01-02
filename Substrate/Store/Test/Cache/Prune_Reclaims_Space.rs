//! # LibraryStore::Test::Cache::Prune_Reclaims_Space: pruning and clearing
//! reclaim freed database pages
//!
//! ## Contract
//!
//! - Pruning a cache database to a byte budget and then compacting it through
//!   `Store::Cache::FactScan::Compact` shrinks the on-disk file to the retained
//!   record set; the retained rows are the newest records.
//! - The stateless `Clear` and `Prune` leaves compact the database after a
//!   non-empty removal, so the file shrinks with the rows.
//! - Compacting an absent cache database is `Ok(false)` and creates nothing.

const Payload_Bytes: usize = 64 * 1024;

const Records: usize = 64;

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

fn Seed(Session: &LibraryStore::Cache::FactScan::Session::FactScanSession) {
	for Index in 0..Records {
		let Record = Envelope(&format!("record-{Index:02}"));

		assert_eq!(Session.Write(&Record), Ok(true));
	}

	assert_eq!(Session.Flush(), Ok(Records));
}

#[test]
fn Fn() {
	let Root = TestSupport::Scratch::Dir::Fn("store-factscan", "compact");

	let Cache = Root.join("cache");

	let Config = Configuration(Cache.clone());

	let Path = LibraryStore::Cache::FactScan::Path::Fn(&Config);

	let Clock = Hosted::Time::Manual_Clock::Manual_Clock::New(1_700_000_000_000);

	// 1. A pruned session plus the shared Compact leaf reclaims the file.
	let Before = {
		let Session = LibraryStore::Cache::FactScan::Session::Open(&Config)
			.expect("opens");

		Seed(&Session);

		drop(Session);

		Bytes(&Path)
	};

	assert!(Before >= 4 * 1024 * 1024, "seeded database is {Before} bytes");

	let Session =
		LibraryStore::Cache::FactScan::Session::Open(&Config).expect("reopens");

	assert_eq!(
		Session.Prune(2 * Payload_Bytes as u64, &Clock),
		Ok(Records - 2)
	);

	assert_eq!(Session.Count(), Ok(2));

	drop(Session);

	assert_eq!(
		LibraryStore::Cache::FactScan::Keys::Fn(&Config).expect("keys"),
		vec![String::from("record-62"), String::from("record-63")]
	);

	let _ =
		LibraryStore::Cache::FactScan::Compact::Fn(&Config).expect("compacts");

	let After = Bytes(&Path);

	assert!(
		After < Before / 4,
		"compacted database is {After} bytes, seeded {Before}"
	);

	assert!(After < 1024 * 1024, "compacted database is {After} bytes");

	// 2. Stateless Clear compacts the emptied database.
	let Before_Clear = {
		let Session = LibraryStore::Cache::FactScan::Session::Open(&Config)
			.expect("opens");

		for Index in 0..32 {
			let Record = Envelope(&format!("clear-{Index:02}"));

			assert_eq!(Session.Write(&Record), Ok(true));
		}

		assert_eq!(Session.Flush(), Ok(32));

		drop(Session);

		Bytes(&Path)
	};

	assert!(
		Before_Clear >= 2 * 1024 * 1024,
		"seeded database is {Before_Clear} bytes"
	);

	assert_eq!(
		LibraryStore::Cache::FactScan::Clear::Fn(&Config, &Clock),
		Ok(34)
	);

	assert_eq!(LibraryStore::Cache::FactScan::Count::Fn(&Config), Ok(0));

	let After_Clear = Bytes(&Path);

	assert!(
		After_Clear < Before_Clear / 4,
		"cleared database is {After_Clear} bytes, seeded {Before_Clear}"
	);

	// 3. Stateless Prune compacts after removing records.
	let Before_Prune = {
		let Session = LibraryStore::Cache::FactScan::Session::Open(&Config)
			.expect("opens");

		Seed(&Session);

		drop(Session);

		Bytes(&Path)
	};

	assert!(
		Before_Prune >= 4 * 1024 * 1024,
		"seeded database is {Before_Prune} bytes"
	);

	let mut Budget = Config.clone();

	Budget.Max_Bytes = 2 * Payload_Bytes as u64;

	assert_eq!(
		LibraryStore::Cache::FactScan::Prune::Fn(&Budget, &Clock),
		Ok(Records - 2)
	);

	assert_eq!(LibraryStore::Cache::FactScan::Count::Fn(&Config), Ok(2));

	let After_Prune = Bytes(&Path);

	assert!(
		After_Prune < Before_Prune / 4,
		"pruned database is {After_Prune} bytes, seeded {Before_Prune}"
	);

	// 4. An absent database stays absent and compacts to false.
	let Missing = Configuration(Root.join("missing"));

	assert_eq!(LibraryStore::Cache::FactScan::Compact::Fn(&Missing), Ok(false));

	assert!(!Missing.Directory.exists());

	TestSupport::Scratch::Clean::Fn(&Root);
}

use std::path::{Path, PathBuf};

use Hosted::FactScan::Configuration;
