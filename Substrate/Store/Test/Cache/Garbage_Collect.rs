//! # LibraryStore::Test::Cache::Garbage_Collect: bounded unreferenced-record GC
//!
//! ## Contract
//!
//! - `Session::Collect_Garbage(Keep, Limit)` removes valid current-generation
//!   records whose key is not in `Keep` in bounded write chunks; keys in
//!   `Keep`, stale-generation records, raw bytes and swapped envelopes stay.
//! - An empty `Keep` removes nothing; `Limit > 0` caps one call and a later
//!   call removes the remaining unreferenced records; a repeated call is
//!   idempotent and live records remain readable throughout (partial GC
//!   safety).
//! - A read-only advisory session returns `Ok(0)` and changes nothing.
//! - The stateless `Garbage_Collect::Fn` leaf removes unreferenced records,
//!   returns the count, and returns `Ok(0)` without creating a database when
//!   the database is absent or `Keep` is empty.

use std::path::PathBuf;

use Hosted::FactScan::Configuration;

fn Configuration(
	Directory: PathBuf,

	Batch_Records: usize,
) -> Configuration::FactScanConfigurationRow {
	Configuration::FactScanConfigurationRow {
		Enabled: true,

		Directory,

		Max_Bytes: 0,

		Batch_Records,

		Batch_Bytes: 0,

		Version: String::from("store-factscan-test/1"),

		Threads: 0,
	}
}

#[test]
fn Fn() {
	let Root = TestSupport::Scratch::Dir::Fn("store-factscan", "garbage");

	let Cache = Root.join("cache");

	let Config = Configuration(Cache, 256);

	let Session =
		LibraryStore::Cache::FactScan::Session::Open(&Config).expect("opens");

	for Key in ["live-1", "live-2", "dead-1", "dead-2", "dead-3"] {
		assert_eq!(Session.Write(&crate::Build_Envelope(Key)), Ok(true));
	}

	// A stale-generation record and a current-generation record are both
	// well-formed envelopes; only the current-generation unreferenced record is
	// GC-eligible, the stale generation stays for Prune.
	let mut Stale = crate::Build_Envelope("stale-1");

	Stale.Version = String::from("store-factscan-test/0");

	assert_eq!(Session.Write(&Stale), Ok(true));

	assert_eq!(Session.Flush(), Ok(6));

	// Raw bytes and a swapped envelope (another key's bytes under this key)
	// are not valid envelopes for their keys and stay for the byte budget.
	assert_eq!(Session.Write_Raw("raw-1", b"raw bytes"), Ok(true));

	assert_eq!(Session.Flush(), Ok(1));

	let Live_Bytes = LibraryStore::Cache::FactScan::Record::Encode(
		&crate::Build_Envelope("live-1"),
	)
	.expect("encode live envelope");

	assert_eq!(Session.Write_Raw("swapped-1", &Live_Bytes), Ok(true));

	assert_eq!(Session.Flush(), Ok(1));

	assert_eq!(Session.Count(), Ok(8));

	let mut Keep = bbtree::unsync::BBTreeSet::new();

	Keep.insert(String::from("live-1"));

	Keep.insert(String::from("live-2"));

	let Empty = bbtree::unsync::BBTreeSet::new();

	// Empty Keep is a safety no-op: a missing/corrupt reference set never
	// mass-deletes the cache.
	assert_eq!(Session.Collect_Garbage(&Empty, 0), Ok(0));

	assert_eq!(Session.Count(), Ok(8));

	// Limit 1: one unreferenced record removed, the rest stay; every live,
	// stale, raw and swapped record is untouched.
	assert_eq!(Session.Collect_Garbage(&Keep, 1), Ok(1));

	assert_eq!(Session.Count(), Ok(7));

	assert!(Session.Read("live-1").is_some());

	assert!(Session.Read("live-2").is_some());

	assert!(Session.Read_Raw("raw-1").is_some());

	assert!(Session.Read_Raw("stale-1").is_some());

	assert!(Session.Read_Raw("swapped-1").is_some());

	// The remaining two unreferenced records are removed by the next call;
	// a third call is idempotent and live records stay readable.
	assert_eq!(Session.Collect_Garbage(&Keep, 0), Ok(2));

	assert_eq!(Session.Count(), Ok(5));

	assert_eq!(Session.Collect_Garbage(&Keep, 0), Ok(0));

	assert_eq!(Session.Count(), Ok(5));

	let Live = Session.Read("live-1").expect("live-1 is retained");

	assert_eq!(Live.Key, "live-1");

	// Read-only advisory fallback: GC is an advisory no-op.
	let Reader = LibraryStore::Cache::FactScan::Session::Open_Advisory(&Config)
		.expect("advisory opens");

	assert!(!Reader.Is_Writable());

	assert_eq!(Reader.Collect_Garbage(&Keep, 0), Ok(0));

	assert!(Reader.Read("live-2").is_some());

	drop(Reader);

	drop(Session);

	// Stateless leaf: removes unreferenced records from an existing database.
	let Leaf = Configuration(Root.join("leaf"), 256);

	{
		let Session = LibraryStore::Cache::FactScan::Session::Open(&Leaf)
			.expect("leaf opens");

		assert_eq!(
			Session.Write(&crate::Build_Envelope("leaf-live")),
			Ok(true)
		);

		assert_eq!(
			Session.Write(&crate::Build_Envelope("leaf-dead")),
			Ok(true)
		);

		assert_eq!(Session.Flush(), Ok(2));
	}

	let mut Leaf_Keep = bbtree::unsync::BBTreeSet::new();

	Leaf_Keep.insert(String::from("leaf-live"));

	assert_eq!(
		LibraryStore::Cache::FactScan::Garbage_Collect::Fn(
			&Leaf, &Leaf_Keep, 0
		),
		Ok(1)
	);

	assert_eq!(LibraryStore::Cache::FactScan::Count::Fn(&Leaf), Ok(1));

	assert!(
		LibraryStore::Cache::FactScan::Read::Fn(&Leaf, "leaf-live").is_some()
	);

	assert!(
		LibraryStore::Cache::FactScan::Read_Raw::Fn(&Leaf, "leaf-dead")
			.is_none()
	);

	// An absent database or an empty Keep creates nothing and removes nothing.
	let Missing = Configuration(Root.join("missing"), 256);

	assert_eq!(
		LibraryStore::Cache::FactScan::Garbage_Collect::Fn(
			&Missing, &Leaf_Keep, 0,
		),
		Ok(0)
	);

	assert!(!Missing.Directory.exists());

	assert_eq!(
		LibraryStore::Cache::FactScan::Garbage_Collect::Fn(&Leaf, &Empty, 0),
		Ok(0)
	);

	assert_eq!(LibraryStore::Cache::FactScan::Count::Fn(&Leaf), Ok(1));

	TestSupport::Scratch::Clean::Fn(&Root);
}
