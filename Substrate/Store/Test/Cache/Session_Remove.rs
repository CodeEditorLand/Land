//! # LibraryStore::Test::Cache::Session_Remove: buffered removal in the shared
//! session batch
//!
//! ## Contract
//!
//! - `Session::Remove` returns `Ok(true)` for a buffered or stored record and
//!   `Ok(false)` for an absent key or a read-only advisory session.
//! - A pending removal is visible to `Read`/`Read_Raw` immediately, commits
//!   with `Flush` (which counts removals with writes) and disappears from
//!   `Count`/`Keys`; removing an absent key changes nothing.
//! - Removing a buffered write cancels it without committing a removal; a later
//!   write cancels a pending removal (identical stored bytes are a no-op,
//!   differing bytes replace the stored record).
//! - A removal obeys the same bounded batch bound as writes and a read-only
//!   advisory session leaves the stored record untouched.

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
	let Root = TestSupport::Scratch::Dir::Fn("store-factscan", "remove");

	let Cache = Root.join("cache");

	let Config = Configuration(Cache, 256);

	let Session =
		LibraryStore::Cache::FactScan::Session::Open(&Config).expect("opens");

	assert_eq!(Session.Write(&crate::Build_Envelope("key-1")), Ok(true));

	assert_eq!(Session.Write(&crate::Build_Envelope("key-2")), Ok(true));

	assert_eq!(Session.Write(&crate::Build_Envelope("key-3")), Ok(true));

	assert_eq!(Session.Flush(), Ok(3));

	assert_eq!(Session.Count(), Ok(3));

	// Absent key: nothing removed.
	assert_eq!(Session.Remove("missing"), Ok(false));

	// Stored record: buffered removal visible to the session, committed by
	// Keys/Count and gone from stateless readers.
	assert_eq!(Session.Remove("key-2"), Ok(true));

	assert!(Session.Read("key-2").is_none());

	assert_eq!(Session.Remove("key-2"), Ok(false));

	assert_eq!(
		Session.Keys().expect("keys"),
		vec![String::from("key-1"), String::from("key-3")]
	);

	assert_eq!(Session.Count(), Ok(2));

	assert_eq!(LibraryStore::Cache::FactScan::Count::Fn(&Config), Ok(2));

	// Buffered write cancelled by a removal: no stored record and no removal.
	assert_eq!(Session.Write(&crate::Build_Envelope("key-4")), Ok(true));

	assert!(Session.Read("key-4").is_some());

	assert_eq!(Session.Remove("key-4"), Ok(true));

	assert!(Session.Read("key-4").is_none());

	assert_eq!(Session.Flush(), Ok(0));

	assert_eq!(Session.Count(), Ok(2));

	assert!(
		LibraryStore::Cache::FactScan::Read::Fn(&Config, "key-4").is_none()
	);

	// Pending removal is not committed until Flush; Flush counts it.
	assert_eq!(Session.Remove("key-1"), Ok(true));

	assert!(Session.Read("key-1").is_none());

	assert_eq!(LibraryStore::Cache::FactScan::Count::Fn(&Config), Ok(2));

	assert_eq!(Session.Flush(), Ok(1));

	assert_eq!(LibraryStore::Cache::FactScan::Count::Fn(&Config), Ok(1));

	assert_eq!(
		LibraryStore::Cache::FactScan::Keys::Fn(&Config).expect("keys"),
		vec![String::from("key-3")]
	);

	// A later write cancels a pending removal: identical stored bytes are a
	// no-op and the stored record stays.
	assert_eq!(Session.Remove("key-3"), Ok(true));

	assert!(Session.Read("key-3").is_none());

	assert_eq!(Session.Write(&crate::Build_Envelope("key-3")), Ok(false));

	assert!(Session.Read("key-3").is_some());

	assert_eq!(Session.Flush(), Ok(0));

	assert_eq!(Session.Count(), Ok(1));

	// A later write with different bytes replaces the record after cancelling
	// the pending removal.
	assert_eq!(Session.Remove("key-3"), Ok(true));

	let mut Replaced = crate::Build_Envelope("key-3");

	Replaced.Payload = b"replacement".to_vec();

	assert_eq!(Session.Write(&Replaced), Ok(true));

	assert_eq!(Session.Flush(), Ok(1));

	assert_eq!(
		Session.Read("key-3").expect("replaced record").Payload,
		b"replacement"
	);

	assert_eq!(Session.Count(), Ok(1));

	drop(Session);

	// A removal obeys the record batch bound: with a bound of one it commits
	// immediately.
	let Bounded = Configuration(Root.join("bounded"), 1);

	let Bounded_Session =
		LibraryStore::Cache::FactScan::Session::Open(&Bounded).expect("opens");

	assert_eq!(
		Bounded_Session.Write(&crate::Build_Envelope("bounded")),
		Ok(true)
	);

	assert_eq!(LibraryStore::Cache::FactScan::Count::Fn(&Bounded), Ok(1));

	assert_eq!(Bounded_Session.Remove("bounded"), Ok(true));

	assert_eq!(LibraryStore::Cache::FactScan::Count::Fn(&Bounded), Ok(0));

	assert_eq!(Bounded_Session.Flush(), Ok(0));

	drop(Bounded_Session);

	// Read-only advisory fallback: removal is an advisory no-op and the stored
	// record stays readable.
	let Writer =
		LibraryStore::Cache::FactScan::Session::Open(&Config).expect("opens");

	assert_eq!(Writer.Write(&crate::Build_Envelope("stored")), Ok(true));

	assert_eq!(Writer.Flush(), Ok(1));

	let Reader = LibraryStore::Cache::FactScan::Session::Open_Advisory(&Config)
		.expect("advisory opens");

	assert!(!Reader.Is_Writable());

	assert_eq!(Reader.Remove("stored"), Ok(false));

	assert!(Reader.Read("stored").is_some());

	drop(Reader);

	drop(Writer);

	assert_eq!(LibraryStore::Cache::FactScan::Count::Fn(&Config), Ok(2));

	TestSupport::Scratch::Clean::Fn(&Root);
}
