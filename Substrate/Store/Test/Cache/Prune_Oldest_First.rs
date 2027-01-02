//! # LibraryStore::Test::Cache::Prune_Oldest_First: bounded GC evicts the
//! oldest stored write timestamps first

use std::path::PathBuf;

use Hosted::FactScan::Configuration;

fn Configuration(
	Directory: PathBuf,
) -> Configuration::FactScanConfigurationRow {
	Configuration::FactScanConfigurationRow {
		Enabled: true,

		Directory,

		Max_Bytes: 0,

		Batch_Records: Hosted::FactScan::Configuration::Default_Batch_Records,

		Batch_Bytes: Hosted::FactScan::Configuration::Default_Batch_Bytes,

		Version: String::from("store-factscan-test/1"),

		Threads: 0,
	}
}

#[test]
fn Fn() {
	let Root = TestSupport::Scratch::Dir::Fn("store-factscan", "prune");

	let Cache = Root.join("cache");

	let Config = Configuration(Cache.clone());

	std::fs::create_dir_all(&Cache).expect("create cache directory");

	let Path = LibraryStore::Cache::FactScan::Path::Fn(&Config);

	// Seed three records with deterministic stored write timestamps.
	{
		let Database = redb::Database::create(&Path).expect("create database");

		let Write = Database.begin_write().expect("begin write");

		{
			let mut Table = Write
				.open_table(Tabular::Storage::Table::Cache::FactScan::Const)
				.expect("open table");

			for (Key, Written) in
				[("oldest", 100u64), ("middle", 200u64), ("newest", 300u64)]
			{
				let Value = LibraryStore::Cache::FactScan::Record::Wrap(
					b"record", Written,
				);

				Table.insert(Key, Value.as_slice()).expect("insert");
			}
		}

		Write.commit().expect("commit seed");
	}

	let Session =
		LibraryStore::Cache::FactScan::Session::Open(&Config).expect("opens");

	assert_eq!(Session.Count(), Ok(3));

	// Each record is six bytes; a budget of twelve keeps the two newest.
	let Clock = Hosted::Time::Manual_Clock::Manual_Clock::New(1_700_000_000_000);

	assert_eq!(Session.Prune(12, &Clock), Ok(1));

	let Keys = Session.Keys().expect("keys");

	assert_eq!(Keys, vec![String::from("middle"), String::from("newest")]);

	// A budget that still fits removes nothing.
	assert_eq!(Session.Prune(12, &Clock), Ok(0));

	assert_eq!(Session.Count(), Ok(2));

	// A budget of one removes both remaining records, oldest first.
	assert_eq!(Session.Prune(1, &Clock), Ok(2));

	assert_eq!(Session.Count(), Ok(0));

	drop(Session);

	TestSupport::Scratch::Clean::Fn(&Root);
}
