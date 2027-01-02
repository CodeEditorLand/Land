//! # Hosted::Test::Scan::Cache::Integrity::PersistedCorruptPayloadsHealForParsedAndDirectoryRecords: corrupt persisted payloads heal for parsed and directory records
//!
//! ## Contract
//!
//! - Persisted parsed and directory entries with valid envelopes but
//!   wrong-typed payloads MUST be corrupt misses that recompute and heal
//!   (persistent misses and writes increase), then serve persisted hits; a
//!   later collection MUST keep both rows with no errors.

/// Wrong-typed persisted payloads for parsed and directory records heal on
/// read and persist for reuse.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanPayloadHeal");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let Dir = Root.join("Dir");

	std::fs::create_dir_all(&Dir).unwrap();

	let A = Dir.join("A.txt");

	std::fs::write(&A, "alpha").unwrap();

	std::fs::write(Dir.join("B.txt"), "beta").unwrap();

	let Parsed =
		Scan::File::Parsed::<String>("scan-test-payload-heal", &A, |Text| {
			Text.to_string()
		})
		.expect("parsed");

	assert_eq!(&*Parsed, "alpha");

	let (Original_SHA, Original_Bytes) =
		Scan::Tree::Directory(&Dir).expect("directory");

	let Cache_Root = Scan::Cache::Bound_Root().expect("root");

	let Entries: Vec<std::path::PathBuf> =
		Hosted::Walk::FilesAny::Fn(&Cache_Root, &[])
			.into_iter()
			.filter(|Path| {
				Path.extension().and_then(|Each| Each.to_str()) == Some("entry")
			})
			.collect();

	assert!(Entries.len() >= 2);

	// Keep every envelope valid but replace each payload with the wrong type:
	// both parsed and directory reads must treat these as corrupt misses and
	// heal.
	for Path in &Entries {
		let Text = std::fs::read_to_string(Path).unwrap();

		let mut Envelope: serde_json::Value =
			serde_json::from_str(&Text).unwrap();

		Envelope["Payload"] =
			serde_json::json!({"Unexpected":"corrupt-payload"});

		std::fs::write(Path, serde_json::to_string(&Envelope).unwrap())
			.unwrap();
	}

	Scan::Cache::Clear();

	let Before_Heal = Scan::Metrics::Snapshot();

	let Healed_A =
		Scan::File::Parsed::<String>("scan-test-payload-heal", &A, |_| {
			String::from("alpha-healed")
		})
		.expect("healed parsed");

	assert_eq!(&*Healed_A, "alpha-healed");

	let (Healed_SHA, Healed_Bytes) =
		Scan::Tree::Directory(&Dir).expect("healed directory");

	assert_eq!(
		(Healed_SHA, Healed_Bytes),
		(Original_SHA.clone(), Original_Bytes)
	);

	let After_Heal = Scan::Metrics::Snapshot();

	assert!(
		After_Heal.Parsed_Persisted_Misses
			> Before_Heal.Parsed_Persisted_Misses
	);

	assert!(After_Heal.Parsed_Writes > Before_Heal.Parsed_Writes);

	assert!(
		After_Heal.Directory_Persisted_Misses
			> Before_Heal.Directory_Persisted_Misses
	);

	assert!(After_Heal.Directory_Writes > Before_Heal.Directory_Writes);

	Scan::Cache::Clear();

	let Before_Hits = Scan::Metrics::Snapshot();

	let Hit_A =
		Scan::File::Parsed::<String>("scan-test-payload-heal", &A, |_| {
			panic!("healed parsed payload must be reused")
		})
		.expect("healed parsed hit");

	assert_eq!(&*Hit_A, "alpha-healed");

	let (Hit_SHA, _) =
		Scan::Tree::Directory(&Dir).expect("healed directory hit");

	assert_eq!(Hit_SHA, Original_SHA);

	let After_Hits = Scan::Metrics::Snapshot();

	assert!(
		After_Hits.Parsed_Persisted_Hits > Before_Hits.Parsed_Persisted_Hits
	);

	assert!(
		After_Hits.Directory_Persisted_Hits
			> Before_Hits.Directory_Persisted_Hits
	);

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert!(Report.Kept >= 2);

	assert_eq!(Report.Errors, 0);

	assert_eq!(Scan::Metrics::Snapshot().Gc_Errors, 0);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
