//! # LibraryStore::Test::Cache::Batch_Commit_And_Flush: bounded buffered commits
//! and explicit flush

use std::path::PathBuf;

use Hosted::FactScan::Configuration;

fn Configuration(
	Directory: PathBuf,

	Batch_Records: usize,

	Batch_Bytes: usize,
) -> Configuration::FactScanConfigurationRow {
	Configuration::FactScanConfigurationRow {
		Enabled: true,

		Directory,

		Max_Bytes: 0,

		Batch_Records,

		Batch_Bytes,

		Version: String::from("store-factscan-test/1"),

		Threads: 0,
	}
}

#[test]
fn Fn() {
	let Root = TestSupport::Scratch::Dir::Fn("store-factscan", "batch");

	let Cache = Root.join("cache");

	// Record-count bound: two buffered records commit together when the bound
	// is reached; the first is invisible to stateless readers until then.
	let Config = Configuration(Cache, 2, 0);

	let Session =
		LibraryStore::Cache::FactScan::Session::Open(&Config).expect("opens");

	assert_eq!(Session.Write(&crate::Build_Envelope("key-1")), Ok(true));

	assert!(
		Session.Read("key-1").is_some(),
		"a buffered record is visible to the session"
	);

	assert_eq!(
		LibraryStore::Cache::FactScan::Count::Fn(&Config),
		Ok(0),
		"a buffered record is not committed yet"
	);

	assert_eq!(Session.Write(&crate::Build_Envelope("key-2")), Ok(true));

	assert_eq!(
		LibraryStore::Cache::FactScan::Count::Fn(&Config),
		Ok(2),
		"the record bound commits the batch"
	);

	assert_eq!(
		Session.Write(&crate::Build_Envelope("key-2")),
		Ok(false),
		"a stored identical record is a no-op"
	);

	// Healing a stored record is buffered and committed by Flush.
	assert_eq!(Session.Write_Raw("key-1", b"corrupt"), Ok(true));

	assert!(Session.Read("key-1").is_none());

	assert!(
		LibraryStore::Cache::FactScan::Read::Fn(&Config, "key-1").is_some(),
		"the stored record is still valid until the flush"
	);

	assert_eq!(Session.Write(&crate::Build_Envelope("key-1")), Ok(true));

	assert_eq!(Session.Flush(), Ok(1));

	assert!(
		LibraryStore::Cache::FactScan::Read::Fn(&Config, "key-1").is_some()
	);

	assert_eq!(Session.Flush(), Ok(0), "an empty batch commits nothing");

	drop(Session);

	// Byte bound: a record larger than the bound commits immediately.
	let Byte_Config = Configuration(Root.join("byte-cache"), 0, 32);

	let Byte_Session =
		LibraryStore::Cache::FactScan::Session::Open(&Byte_Config)
			.expect("opens");

	let mut Large = crate::Build_Envelope("large");

	Large.Payload = vec![7u8; 64];

	assert_eq!(Byte_Session.Write(&Large), Ok(true));

	assert_eq!(
		LibraryStore::Cache::FactScan::Count::Fn(&Byte_Config),
		Ok(1),
		"the byte bound commits the batch"
	);

	drop(Byte_Session);

	// Dropping the session commits the last buffered batch.
	let Drop_Config = Configuration(Root.join("drop-cache"), 256, 0);

	{
		let Drop_Session =
			LibraryStore::Cache::FactScan::Session::Open(&Drop_Config)
				.expect("opens");

		assert_eq!(
			Drop_Session.Write(&crate::Build_Envelope("dropped")),
			Ok(true)
		);

		assert_eq!(
			LibraryStore::Cache::FactScan::Count::Fn(&Drop_Config),
			Ok(0)
		);
	}

	assert_eq!(
		LibraryStore::Cache::FactScan::Count::Fn(&Drop_Config),
		Ok(1),
		"dropping the session commits the batch"
	);

	// The stateless write commits explicitly and returns the changed flag.
	assert_eq!(
		LibraryStore::Cache::FactScan::Write::Fn(
			&Drop_Config,
			&crate::Build_Envelope("dropped"),
		),
		Ok(false)
	);

	assert_eq!(
		LibraryStore::Cache::FactScan::Write::Fn(
			&Drop_Config,
			&crate::Build_Envelope("stateless"),
		),
		Ok(true)
	);

	assert_eq!(LibraryStore::Cache::FactScan::Count::Fn(&Drop_Config), Ok(2));

	// Prune commits the buffered batch before enforcing the budget.
	let Prune_Config = Configuration(Root.join("prune-cache"), 256, 0);

	let Prune_Session =
		LibraryStore::Cache::FactScan::Session::Open(&Prune_Config)
			.expect("opens");

	assert_eq!(Prune_Session.Write(&crate::Build_Envelope("p1")), Ok(true));

	assert_eq!(Prune_Session.Write(&crate::Build_Envelope("p2")), Ok(true));

	let Clock = Hosted::Time::Manual_Clock::Manual_Clock::New(1_700_000_000_000);

	assert_eq!(Prune_Session.Prune(1, &Clock), Ok(2));

	assert_eq!(LibraryStore::Cache::FactScan::Count::Fn(&Prune_Config), Ok(0));

	drop(Prune_Session);

	// Clear commits then removes the buffered records.
	let Clear_Config = Configuration(Root.join("clear-cache"), 256, 0);

	let Clear_Session =
		LibraryStore::Cache::FactScan::Session::Open(&Clear_Config)
			.expect("opens");

	assert_eq!(Clear_Session.Write(&crate::Build_Envelope("c1")), Ok(true));

	assert_eq!(Clear_Session.Clear(), Ok(1));

	assert_eq!(Clear_Session.Count(), Ok(0));

	drop(Clear_Session);

	TestSupport::Scratch::Clean::Fn(&Root);
}
