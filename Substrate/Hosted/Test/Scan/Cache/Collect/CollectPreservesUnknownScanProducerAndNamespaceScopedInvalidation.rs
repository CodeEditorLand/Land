//! # Hosted::Test::Scan::Cache::Collect::CollectPreservesUnknownScanProducerAndNamespaceScopedInvalidation: collection preserves unknown scan producers and foreign namespaces
//!
//! ## Contract
//!
//! - `Scan::Cache::Collect_After_Write` MUST keep foreign-namespace entries and
//!   forward-compatible unknown scan-producer entries with zero evictions and
//!   no errors; `Scan::Cache::Invalidate_Path` MUST evict only scan-namespace
//!   records for the path and leave a foreign-namespace record naming the same
//!   path untouched.

/// Collection and path invalidation are scoped to the scan namespace and keep
/// unknown scan producers.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanNamespaceScope");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let File = Root.join("file.txt");

	std::fs::write(&File, "alpha").unwrap();

	let Parsed = Scan::File::Parsed::<String>(
		"scan-test-namespace-scope",
		&File,
		|Text| Text.to_string(),
	)
	.expect("parsed");

	assert_eq!(&*Parsed, "alpha");

	let Manager = Scan::Cache::Persistent().expect("persistent");

	let Foreign_Key = Hosted::Cache::Key::Key::Of(
		"foreign-cache",
		&format!("foreign|{}", File.display()),
		"foreign/1",
		"source",
	)
	.expect("foreign key");

	Manager
		.Write(&Foreign_Key, &String::from("foreign-value"))
		.expect("write foreign entry");

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert!(Report.Kept >= 1);

	assert_eq!(Report.File_Evicted, 0);

	assert_eq!(Report.Errors, 0);

	match Manager.Read::<String>(&Foreign_Key) {
		Hosted::Cache::Manager::Read::Hit(Value) => {
			assert_eq!(Value, "foreign-value");
		},

		_ => panic!("foreign namespace entry must survive scan collection"),
	}

	// Exact-path invalidation evicts only scan-namespace records for the path;
	// a foreign-namespace record naming the same path is left untouched.
	assert!(Scan::Cache::Invalidate_Path(&File) >= 1);

	match Manager.Read::<String>(&Foreign_Key) {
		Hosted::Cache::Manager::Read::Hit(Value) => {
			assert_eq!(Value, "foreign-value");
		},

		_ => panic!("foreign namespace entry must survive path invalidation"),
	}

	// A forward-compatible unknown producer inside the scan namespace is kept
	// by collection rather than classified as stale or invalid.
	let Unknown_Key = Hosted::Cache::Key::Key::Of(
		Scan::Cache::Namespace,
		&format!("unknown|{}", File.display()),
		"land.scan.unknown/1",
		"source",
	)
	.expect("unknown key");

	Manager
		.Write(&Unknown_Key, &String::from("unknown-value"))
		.expect("write unknown entry");

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert!(Report.Kept >= 1);

	assert_eq!(Report.File_Evicted, 0);

	assert_eq!(Report.Invalid_Evicted, 0);

	assert_eq!(Report.Errors, 0);

	match Manager.Read::<String>(&Unknown_Key) {
		Hosted::Cache::Manager::Read::Hit(Value) => {
			assert_eq!(Value, "unknown-value");
		},

		_ => panic!("unknown scan producer entry must survive scan collection"),
	}

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
