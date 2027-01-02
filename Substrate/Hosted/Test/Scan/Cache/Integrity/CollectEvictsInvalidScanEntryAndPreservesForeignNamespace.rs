//! # Hosted::Test::Scan::Cache::Integrity::CollectEvictsInvalidScanEntryAndPreservesForeignNamespace: collection evicts invalid scan entries and preserves foreign namespaces
//!
//! ## Contract
//!
//! - `Scan::Cache::Collect_After_Write` MUST evict an invalid scan-namespace
//!   entry whose name lacks the owner separator and preserve a
//!   foreign-namespace entry and its value, with no file or directory
//!   evictions, no errors and `Kept = 0`.

/// Invalid scan-namespace entries are evicted while foreign-namespace entries
/// survive collection.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanInvalid");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let Manager = Scan::Cache::Persistent().expect("persistent");

	let Invalid_Key = Hosted::Cache::Key::Key::Of(
		Scan::Cache::Namespace,
		"invalid-name-without-separator",
		Scan::Cache::Parsed_Producer,
		"source",
	)
	.expect("invalid key");

	Manager
		.Write(&Invalid_Key, &String::from("invalid-value"))
		.expect("write invalid entry");

	let Foreign_Key = Hosted::Cache::Key::Key::Of(
		"foreign-cache",
		"foreign|entry",
		"foreign/1",
		"source",
	)
	.expect("foreign key");

	Manager
		.Write(&Foreign_Key, &String::from("foreign-value"))
		.expect("write foreign entry");

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert!(Report.Invalid_Evicted >= 1);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.File_Evicted, 0);

	assert_eq!(Report.Directory_Evicted, 0);

	assert!(Report.Errors == 0);

	let Entries = Manager.Entries();

	assert!(Entries.iter().any(|Entry| {
		Entry.Namespace == "foreign-cache" && Entry.Name == "foreign|entry"
	}));

	assert!(!Entries.iter().any(|Entry| {
		Entry.Namespace == Scan::Cache::Namespace
			&& Entry.Name == "invalid-name-without-separator"
	}));

	match Manager.Read::<String>(&Foreign_Key) {
		Hosted::Cache::Manager::Read::Hit(Value) => {
			assert_eq!(Value, "foreign-value");
		},

		_ => panic!("foreign namespace entry must survive scan collection"),
	}

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
