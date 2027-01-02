//! # Hosted::Test::StageCache::Collect::CollectWithDeadRecordsSharedExpired: shared expired metrics
//!
//! ## Contract
//!
//! - `Fn`: a slot expired past `Max_Age` is collected by `Collect_With_Dead`
//!   (`Expired == 1`, `Snapshot.Entries == 0`) and shared `Expired` and
//!   `Pruned` metrics record the removal.

/// Expired slots are collected and record shared expiry metrics.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = crate::Harness::Temporary::Fn("collect-shared-expired");

	std::fs::create_dir_all(&Root).expect("root");

	let Limits = Hosted::Cache::Limits::Limits {
		Max_Entries: 0,

		Max_Age: Some(Duration::from_millis(1)),

		Max_Bytes: None,

		Temp_Grace: Duration::ZERO,
		..Hosted::Cache::Limits::Limits::default()
	};

	let Manager = Manager::New(
		Root.join("cache"),
		Policy::Persistent().With_Limits(Limits),
	);

	let Identity = crate::Harness::IdentityOf::Fn(
		"generator/1",
		"input-expired",
		"configuration-a",
	);

	let At = "expired.txt";

	let Content = b"expired output\n";

	std::fs::write(Root.join(At), Content).expect("output");

	let Outputs = vec![Output {
		At: At.to_string(),

		Digest: Hosted::Digest::Bytes::Fn(Content),
	}];

	let Marker = crate::Harness::MarkerOf::Fn(&Identity, Outputs);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	std::thread::sleep(Duration::from_millis(20));

	let Before = Hosted::Cache::Metrics::Shared().Snapshot();

	let Report = Collect_With_Dead(&Manager, None, &|_| false);

	assert_eq!(Report.Expired, 1);

	assert_eq!(Report.Snapshot.Entries, 0);

	let After = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(After.Expired >= Before.Expired + 1);

	assert!(After.Pruned >= Before.Pruned + Report.Pruned);

	let _ = std::fs::remove_dir_all(&Root);
}

use std::time::Duration;

use Hosted::{
	Cache::{Manager::Manager, Policy::CachePolicyRow as Policy},
	Stage::Cache::{Collect_With_Dead, Identity, Marker, Output, Record},
};
