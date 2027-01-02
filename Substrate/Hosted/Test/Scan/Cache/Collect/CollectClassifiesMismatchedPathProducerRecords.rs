//! # Hosted::Test::Scan::Cache::Collect::CollectClassifiesMismatchedPathProducerRecords: collection classifies mismatched path and producer records
//!
//! ## Contract
//!
//! - `Scan::Cache::Collect_After_Write` MUST classify a directory-producer
//!   record keyed under a file path as a stale directory record and a
//!   parsed-producer record keyed under a directory path as a stale parsed
//!   record, with no invalid evictions, errors or kept rows and a `Gc_Removed`
//!   delta of at least two.

/// Collection classifies records whose path kind does not match their
/// producer.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanPathProducerMismatch");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let File = Root.join("file.txt");

	let Dir = Root.join("dir");

	std::fs::write(&File, "x").unwrap();

	std::fs::create_dir_all(&Dir).unwrap();

	let Manager = Scan::Cache::Persistent().expect("persistent");

	let Directory_Key = Hosted::Cache::Key::Key::Of(
		Scan::Cache::Namespace,
		&format!("directory|{}", File.display()),
		Scan::Cache::Directory_Producer,
		"source",
	)
	.expect("directory key");

	Manager
		.Write(
			&Directory_Key,
			&serde_json::json!({"Bytes":0,"Manifest":"","SHA256":""}),
		)
		.expect("write directory record");

	let Parsed_Key = Hosted::Cache::Key::Key::Of(
		Scan::Cache::Namespace,
		&format!("kind|{}", Dir.display()),
		Scan::Cache::Parsed_Producer,
		"source",
	)
	.expect("parsed key");

	Manager
		.Write(&Parsed_Key, &String::from("x"))
		.expect("write parsed record");

	let Before = Scan::Metrics::Snapshot();

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert_eq!(Report.Directory_Evicted, 1);

	assert_eq!(Report.File_Evicted, 1);

	assert_eq!(Report.Invalid_Evicted, 0);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Errors, 0);

	assert!(Scan::Metrics::Snapshot().Gc_Removed >= Before.Gc_Removed + 2);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
