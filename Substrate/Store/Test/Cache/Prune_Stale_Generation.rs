//! # LibraryStore::Test::Cache::Prune_Stale_Generation: the bounded prune
//! evicts records from other collector versions before applying the budget
//!
//! ## Contract
//!
//! - A record whose envelope `Version` differs from the configuration `Version`
//!   is removed by a prune even when the total record bytes fit the budget,
//!   regardless of its stored write timestamp.
//! - `Prune(0, Clock)` disables the prune entirely and removes nothing,
//!   including stale-generation records.
//! - Records whose header is not a well-formed envelope (raw or corrupt bytes)
//!   carry no envelope version and stay subject to oldest-first budget eviction
//!   only.

fn Configuration(
	Directory: PathBuf,
) -> Configuration::FactScanConfigurationRow {
	Configuration::FactScanConfigurationRow {
		Enabled: true,

		Directory,

		Max_Bytes: 0,

		Batch_Records: Hosted::FactScan::Configuration::Default_Batch_Records,

		Batch_Bytes: Hosted::FactScan::Configuration::Default_Batch_Bytes,

		Version: String::from("store-factscan-test/2"),

		Threads: 0,
	}
}

fn Envelope(
	Key: &str,

	Version: &str,
) -> LibraryStore::Cache::FactScan::Record::Envelope {
	LibraryStore::Cache::FactScan::Record::Envelope {
		Schema: Hosted::FactScan::Schema.to_string(),

		Key: Key.to_string(),

		Version: Version.to_string(),

		Relative: String::from("vs/a.ts"),

		Content_SHA256: String::from("content-sha"),

		Kinds_SHA256: String::from("kinds-sha"),

		Enums_SHA256: String::from("enums-sha"),

		Payload: b"payload".to_vec(),
	}
}

#[test]
fn Fn() {
	let Root = TestSupport::Scratch::Dir::Fn("store-factscan", "prune-stale");

	let Cache = Root.join("cache");

	let Config = Configuration(Cache.clone());

	let Path = LibraryStore::Cache::FactScan::Path::Fn(&Config);

	std::fs::create_dir_all(&Cache).expect("create cache directory");

	// Seed one current-generation record, one newer stale-generation record
	// and one raw record that is not a decodable envelope.
	{
		let Database = redb::Database::create(&Path).expect("create database");

		let Write = Database.begin_write().expect("begin write");

		{
			let mut Table = Write
				.open_table(Tabular::Storage::Table::Cache::FactScan::Const)
				.expect("open table");

			let Current = LibraryStore::Cache::FactScan::Record::Encode(
				&Envelope("current", "store-factscan-test/2"),
			)
			.expect("encode current");

			let Stale = LibraryStore::Cache::FactScan::Record::Encode(
				&Envelope("stale", "store-factscan-test/1"),
			)
			.expect("encode stale");

			let Raw = b"raw record".to_vec();

			for (Key, Record, Written) in [
				("current", Current, 100u64),
				("raw", Raw, 200u64),
				("stale", Stale, 300u64),
			] {
				let Value = LibraryStore::Cache::FactScan::Record::Wrap(
					&Record, Written,
				);

				Table.insert(Key, Value.as_slice()).expect("insert");
			}
		}

		Write.commit().expect("commit seed");
	}

	let Session =
		LibraryStore::Cache::FactScan::Session::Open(&Config).expect("opens");

	let Clock = Hosted::Time::Manual_Clock::Manual_Clock::New(1_700_000_000_000);

	assert_eq!(Session.Count(), Ok(3));

	// A zero budget disables the prune: nothing is removed, including the stale
	// generation.
	assert_eq!(Session.Prune(0, &Clock), Ok(0));

	assert_eq!(Session.Count(), Ok(3));

	// A budget that fits every record still evicts the stale generation: it is
	// newer than the current record, so eviction is version-based, not
	// age-based.
	assert_eq!(Session.Prune(1_000_000, &Clock), Ok(1));

	assert_eq!(
		Session.Keys().expect("keys"),
		vec![String::from("current"), String::from("raw")]
	);

	// A second prune inside the budget removes nothing.
	assert_eq!(Session.Prune(1_000_000, &Clock), Ok(0));

	// The remaining current and raw records are then evicted by the budget.
	assert_eq!(Session.Prune(1, &Clock), Ok(2));

	assert_eq!(Session.Count(), Ok(0));

	drop(Session);

	TestSupport::Scratch::Clean::Fn(&Root);
}

use std::path::PathBuf;

use Hosted::FactScan::Configuration;
