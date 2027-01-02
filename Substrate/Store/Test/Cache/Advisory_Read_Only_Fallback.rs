//! # LibraryStore::Test::Cache::Advisory_Read_Only_Fallback: a refused writer
//! falls back to a read-only session over the existing database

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
	let Root = TestSupport::Scratch::Dir::Fn("store-factscan", "advisory");

	let Cache = Root.join("cache");

	let Config = Configuration(Cache);

	// An empty cache directory is refused by both opens.
	let Empty = Configuration(PathBuf::new());

	assert!(LibraryStore::Cache::FactScan::Session::Open(&Empty).is_err());

	assert!(
		LibraryStore::Cache::FactScan::Session::Open_Advisory(&Empty).is_err()
	);

	// With no database yet the advisory open becomes the strict writer.
	let Fresh = Configuration(Root.join("fresh"));

	let Fresh_Session =
		LibraryStore::Cache::FactScan::Session::Open_Advisory(&Fresh)
			.expect("advisory opens the writer when free");

	assert!(Fresh_Session.Is_Writable());

	drop(Fresh_Session);

	let Writer =
		LibraryStore::Cache::FactScan::Session::Open(&Config).expect("opens");

	assert!(Writer.Is_Writable());

	assert_eq!(Writer.Write(&crate::Build_Envelope("stored")), Ok(true));

	assert_eq!(Writer.Flush(), Ok(1));

	// Single-writer invariant: a second strict writer is refused in this
	// process and the stateless write reports the refusal.
	assert!(LibraryStore::Cache::FactScan::Session::Open(&Config).is_err());

	assert!(
		LibraryStore::Cache::FactScan::Write::Fn(
			&Config,
			&crate::Build_Envelope("stateless"),
		)
		.is_err()
	);

	// The advisory open falls back to a read-only session: stored records
	// read back, writes are advisory no-ops and prune removes nothing.
	let Reader = LibraryStore::Cache::FactScan::Session::Open_Advisory(&Config)
		.expect("advisory opens");

	assert!(!Reader.Is_Writable());

	let Loaded = Reader.Read("stored").expect("stored record is reused");

	assert_eq!(Loaded.Payload, b"payload");

	assert_eq!(Reader.Count(), Ok(1));

	assert_eq!(Reader.Keys().expect("keys"), vec![String::from("stored")]);

	assert_eq!(Reader.Write(&crate::Build_Envelope("skipped")), Ok(false));

	assert_eq!(Reader.Write_Raw("stored", b"corrupt"), Ok(false));

	assert_eq!(Reader.Flush(), Ok(0));

	let Clock = Hosted::Time::Manual_Clock::Manual_Clock::New(1_700_000_000_000);

	assert_eq!(Reader.Prune(1, &Clock), Ok(0));

	assert!(Reader.Clear().is_err());

	assert_eq!(
		LibraryStore::Cache::FactScan::Count::Fn(&Config),
		Ok(1),
		"read-only writes persisted nothing"
	);

	assert!(
		Reader.Read("stored").is_some(),
		"a read-only write did not corrupt the stored record"
	);

	// A read-only handle follows the writer's later commits.
	assert_eq!(Writer.Write(&crate::Build_Envelope("later")), Ok(true));

	assert_eq!(Writer.Flush(), Ok(1));

	assert!(
		Reader.Read("later").is_some(),
		"the read-only handle follows writer commits"
	);

	drop(Reader);

	drop(Writer);

	// Once the writer is gone a strict writer opens again.
	let Reopened =
		LibraryStore::Cache::FactScan::Session::Open(&Config).expect("reopens");

	assert!(Reopened.Is_Writable());

	drop(Reopened);

	TestSupport::Scratch::Clean::Fn(&Root);
}
