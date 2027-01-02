//! # Hosted::Test::Scan::Cache::Integrity::CollectKeepsValidEnvelopeWrongPayloadUntilRead: collection keeps valid envelopes with wrong payloads until read
//!
//! ## Contract
//!
//! - `Scan::Cache::Collect_After_Write` MUST keep a valid-envelope
//!   wrong-payload entry (`Kept = 1`, no file or invalid evictions,
//!   `Bounds.Corrupt_Removed = 0`) and count it in `Gc_Kept` without growing
//!   `Gc_Removed`; the next read MUST treat it as a persisted miss, heal it and
//!   persist the healed value.

/// Collection keeps a wrong-payload entry until a read heals it.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanPayloadCollectKept");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let File = Root.join("file.txt");

	std::fs::write(&File, "alpha").unwrap();

	let First =
		Scan::File::Parsed::<String>("scan-test-payload-kept", &File, |Text| {
			Text.to_string()
		})
		.expect("first");

	assert_eq!(&*First, "alpha");

	let Cache_Root = Scan::Cache::Bound_Root().expect("root");

	let Entries: Vec<std::path::PathBuf> =
		Hosted::Walk::FilesAny::Fn(&Cache_Root, &[])
			.into_iter()
			.filter(|Path| {
				Path.extension().and_then(|Each| Each.to_str()) == Some("entry")
			})
			.collect();

	assert!(!Entries.is_empty());

	for Path in &Entries {
		let Text = std::fs::read_to_string(Path).unwrap();

		let Ok(mut Envelope) = serde_json::from_str::<serde_json::Value>(&Text)
		else {
			continue;
		};

		if Envelope.get("Namespace").and_then(|Each| Each.as_str())
			!= Some(Scan::Cache::Namespace)
		{
			continue;
		}

		Envelope["Payload"] = serde_json::json!({"Unexpected":"wrong-payload"});

		std::fs::write(Path, serde_json::to_string(&Envelope).unwrap())
			.unwrap();
	}

	Scan::Cache::Clear();

	let Before = Scan::Metrics::Snapshot();

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert_eq!(Report.Kept, 1);

	assert_eq!(Report.File_Evicted, 0);

	assert_eq!(Report.Invalid_Evicted, 0);

	assert_eq!(Report.Errors, 0);

	assert_eq!(Report.Bounds.Corrupt_Removed, 0);

	let After = Scan::Metrics::Snapshot();

	assert_eq!(After.Gc_Kept, Before.Gc_Kept + 1);

	assert_eq!(After.Gc_Removed, Before.Gc_Removed);

	assert_eq!(After.Gc_Errors, Before.Gc_Errors);

	let Before_Read = Scan::Metrics::Snapshot();

	let Healed =
		Scan::File::Parsed::<String>("scan-test-payload-kept", &File, |_| {
			String::from("healed-after-collect")
		})
		.expect("healed");

	assert_eq!(&*Healed, "healed-after-collect");

	assert!(
		Scan::Metrics::Snapshot().Parsed_Persisted_Misses
			> Before_Read.Parsed_Persisted_Misses
	);

	Scan::Cache::Clear();

	let Hit =
		Scan::File::Parsed::<String>("scan-test-payload-kept", &File, |_| {
			panic!("healed record must be reused")
		})
		.expect("hit");

	assert_eq!(&*Hit, "healed-after-collect");

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
