//! # Hosted::Test::Scan::File::LargeTextReaderParsesPooledJSONAndInvalidates:
//! large pooled JSON text, parsed metadata and invalidation
//!
//! ## Contract
//!
//! - `Scan::File::Text` MUST read a large (over 300 KB) pooled JSON file and
//!   serve repeated reads from cache; `Scan::File::Digest` MUST derive from
//!   cached text and `Scan::File::Parsed` MUST parse and persist the pooled
//!   rows.
//! - Changing the file MUST make `Scan::Cache::Collect_After_Write` evict the
//!   stale rows and MUST make later text, digest and parsed reads reflect the
//!   new content.

/// A large pooled JSON file is cached, parsed and persisted, then invalidated
/// after the file changes.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanLargeText");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.unwrap();

	Scan::Cache::Bind(&Root);

	let File = Root.join("pooled.json");

	let Pool: Vec<String> = (0..5000usize)
		.map(|Index| {
			format!(
				"shared-pool-entry-{Index:04}-padding-padding-padding-padding"
			)
		})
		.collect();

	let Rows: Vec<serde_json::Value> = (0..1000usize)
		.map(|Index| {
			serde_json::json!({
				"Method":Index % 7,
				"Owner":0,
				"Reason":1,
				"ReturnType":2,
				"Shape":Index % 50
			})
		})
		.collect();

	let Text = serde_json::to_string(&serde_json::json!({
		"Pool":Pool,
		"Rows":Rows
	}))
	.expect("large pooled json");

	assert!(Text.len() > 300_000, "expected large text, got {}", Text.len());

	std::fs::write(&File, &Text).unwrap();

	let Before_Read = Scan::Metrics::Snapshot();

	let Read = Scan::File::Text(&File).expect("large text");

	assert_eq!(Read.len(), Text.len());

	assert_eq!(&*Read, Text.as_str());

	assert!(Scan::Metrics::Snapshot().Text_Misses > Before_Read.Text_Misses);

	let Before_Hit = Scan::Metrics::Snapshot();

	assert_eq!(
		&*Scan::File::Text(&File).expect("cached large text"),
		Text.as_str()
	);

	assert!(Scan::Metrics::Snapshot().Text_Hits > Before_Hit.Text_Hits);

	let Before_Digest = Scan::Metrics::Snapshot();

	let (SHA, Bytes) =
		Scan::File::Digest(&File).expect("digest from cached text");

	assert_eq!(SHA, Digest::Bytes::Fn(Text.as_bytes()));

	assert_eq!(Bytes, Text.len() as u64);

	assert!(Scan::Metrics::Snapshot().File_Hits > Before_Digest.File_Hits);

	let Parsed = Scan::File::Parsed::<serde_json::Value>(
		"scan-test-large-pooled-json",
		&File,
		|Source| serde_json::from_str(Source).expect("valid pooled json"),
	)
	.expect("parsed pooled json");

	assert_eq!(
		Parsed
			.get("Rows")
			.and_then(|Each| Each.as_array())
			.map(|Each| Each.len()),
		Some(1000)
	);

	assert_eq!(
		Parsed
			.get("Pool")
			.and_then(|Each| Each.as_array())
			.map(|Each| Each.len()),
		Some(5000)
	);

	let Before_Persist = Scan::Metrics::Snapshot();

	Scan::Cache::Clear();

	let Cached = Scan::File::Parsed::<serde_json::Value>(
		"scan-test-large-pooled-json",
		&File,
		|_| {
			panic!(
				"unchanged large pooled JSON must come from the persistent cache"
			)
		},
	)
	.expect("persistent pooled json");

	assert_eq!(
		Cached
			.get("Rows")
			.and_then(|Each| Each.as_array())
			.map(|Each| Each.len()),
		Some(1000)
	);

	assert!(
		Scan::Metrics::Snapshot().Parsed_Persisted_Hits
			> Before_Persist.Parsed_Persisted_Hits
	);

	let Mutated =
		Text.replacen("shared-pool-entry-0000", "mutated-pool-entry-0000", 1);

	assert_ne!(Mutated, Text);

	std::fs::write(&File, &Mutated).unwrap();

	let Before_Collect = Scan::Metrics::Snapshot();

	let Report = Scan::Cache::Collect_After_Write(&Root);

	assert!(Report.Bound);

	assert!(Report.File_Evicted >= 1);

	assert_eq!(Report.Errors, 0);

	assert!(Scan::Metrics::Snapshot().Gc_Removed > Before_Collect.Gc_Removed);

	assert_eq!(
		&*Scan::File::Text(&File).expect("mutated text"),
		Mutated.as_str()
	);

	let (Mutated_SHA, Mutated_Bytes) =
		Scan::File::Digest(&File).expect("mutated digest");

	assert_eq!(Mutated_SHA, Digest::Bytes::Fn(Mutated.as_bytes()));

	assert_eq!(Mutated_Bytes, Mutated.len() as u64);

	let Mutated_Value = Scan::File::Parsed::<serde_json::Value>(
		"scan-test-large-pooled-json",
		&File,
		|Source| serde_json::from_str(Source).expect("valid mutated json"),
	)
	.expect("mutated pooled json");

	assert_eq!(
		Mutated_Value
			.get("Pool")
			.and_then(|Each| Each.as_array())
			.and_then(|Each| Each.first())
			.and_then(|Each| Each.as_str()),
		Some("mutated-pool-entry-0000-padding-padding-padding-padding")
	);

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{Digest, Scan};
