//! # LibraryStore::Test::Cache::Session_Read_Write_Heal: one session heals,
//! counts, prunes and clears records

use std::path::{Path, PathBuf};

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

fn JSON_Or_Temp_Files(Directory: &Path) -> usize {
	let Ok(Entries) = std::fs::read_dir(Directory) else {
		return 0;
	};

	Entries
		.flatten()
		.filter(|Each| {
			matches!(
				Each.path().extension().and_then(|Each| Each.to_str()),
				Some("json") | Some("tmp")
			)
		})
		.count()
}

#[test]
fn Fn() {
	let Root = TestSupport::Scratch::Dir::Fn("store-factscan", "session");

	let Cache = Root.join("cache");

	let Config = Configuration(Cache.clone());

	let Database = LibraryStore::Cache::FactScan::Path::Fn(&Config);

	assert_eq!(Database, Cache.join("records.redb"));

	let Session =
		LibraryStore::Cache::FactScan::Session::Open(&Config).expect("opens");

	let First = crate::Build_Envelope("key-1");

	assert_eq!(Session.Write(&First), Ok(true));

	assert_eq!(Session.Write(&First), Ok(false));

	let Loaded = Session.Read("key-1").expect("record reads back");

	assert_eq!(Loaded.Payload, First.Payload);

	assert_eq!(Loaded.Key, "key-1");

	assert_eq!(Loaded.Version, "store-factscan-test/1");

	assert_eq!(Loaded.Relative, "vs/a.ts");

	assert_eq!(Loaded.Content_SHA256, "content-sha");

	assert_eq!(Loaded.Kinds_SHA256, "kinds-sha");

	assert_eq!(Loaded.Enums_SHA256, "enums-sha");

	// A corrupt record is a miss and is healed by the next write.
	assert_eq!(Session.Write_Raw("key-1", b"corrupt"), Ok(true));

	assert!(Session.Read("key-1").is_none());

	assert_eq!(Session.Write(&First), Ok(true));

	assert!(Session.Read("key-1").is_some());

	// A record stored under another key's bytes is a miss.
	let Second = crate::Build_Envelope("key-2");

	assert_eq!(Session.Write(&Second), Ok(true));

	assert_eq!(Session.Write_Raw("key-1", b"LFC1not-a-record"), Ok(true));

	assert!(Session.Read("key-1").is_none());

	assert_eq!(Session.Write(&First), Ok(true));

	assert_eq!(Session.Count(), Ok(2));

	let Keys = Session.Keys().expect("keys");

	assert_eq!(Keys, vec![String::from("key-1"), String::from("key-2")]);

	// Stateless readers see the same rows while the session is open.
	assert_eq!(LibraryStore::Cache::FactScan::Count::Fn(&Config), Ok(2));

	assert!(
		LibraryStore::Cache::FactScan::Read::Fn(&Config, "key-1").is_some()
	);

	assert_eq!(
		LibraryStore::Cache::FactScan::Keys::Fn(&Config).expect("keys"),
		Keys
	);

	assert_eq!(JSON_Or_Temp_Files(&Cache), 0);

	// Pruning to a tiny budget removes every record.
	let mut Budget = Config.clone();

	Budget.Max_Bytes = 1;

	let Clock = Hosted::Time::Manual_Clock::Manual_Clock::New(1_700_000_000_000);

	assert_eq!(Session.Prune(Budget.Max_Bytes, &Clock), Ok(2));

	assert_eq!(Session.Count(), Ok(0));

	assert!(Session.Read("key-1").is_none());

	// Clear removes the remaining records and returns how many.
	assert_eq!(Session.Write(&First), Ok(true));

	assert_eq!(Session.Write(&Second), Ok(true));

	assert_eq!(Session.Clear(), Ok(2));

	assert_eq!(Session.Count(), Ok(0));

	drop(Session);

	// Stateless prune and clear return 0 and create nothing for a missing
	// database.
	let Missing = Configuration(Root.join("missing"));

	assert_eq!(
		LibraryStore::Cache::FactScan::Prune::Fn(&Missing, &Clock),
		Ok(0)
	);

	assert_eq!(
		LibraryStore::Cache::FactScan::Clear::Fn(&Missing, &Clock),
		Ok(0)
	);

	assert!(!Missing.Directory.exists());

	assert_eq!(LibraryStore::Cache::FactScan::Count::Fn(&Missing), Ok(0));

	TestSupport::Scratch::Clean::Fn(&Root);
}
