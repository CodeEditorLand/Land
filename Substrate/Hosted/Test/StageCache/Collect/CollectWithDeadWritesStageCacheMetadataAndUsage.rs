//! Hosted::Test::StageCache::Collect::CollectWithDeadWritesStageCacheMetadataAndUsage: stage-cache metadata and usage written on collection
//!
//! ## Contract
//!
//! - `Fn`: `Collect_With_Dead` evicts the dead slot and its object, then
//!   stage-cache `Metadata` at the stage manager root records the
//!   `stage-cache` label, `Collects`, `Last_Evicted`, `Last_Objects_Removed`
//!   and zero entries and objects, matching `Usage`.

/// Collection writes stage-cache metadata and usage after dead eviction.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = crate::Harness::Temporary::Fn("collect-metadata");

	std::fs::create_dir_all(&Root).expect("root");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.expect("workspace manifest");

	let Manager = Hosted::Stage::Cache::Manager_Of(&Root);

	assert_eq!(
		Manager.Root(),
		Hosted::Cache::Layout::Directory(
			&Root,
			Hosted::Cache::Layout::Kind::Stage
		)
	);

	let Identity = crate::Harness::IdentityOf::Fn("generator/1", "input-a", "configuration-a");

	let At = "output.txt";

	let Content = b"collect metadata output\n";

	std::fs::write(Root.join(At), Content).expect("output");

	let Digest = Hosted::Digest::Bytes::Fn(Content);

	let Outputs = vec![Output { At: At.to_string(), Digest }];

	let Marker = crate::Harness::MarkerOf::Fn(&Identity, Outputs);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	let Dead = |_Entry: &Hosted::Cache::Entry::Entry| true;

	let Dead_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Dead;

	let Removed = Collect_With_Dead(&Manager, None, Dead_Ref);

	assert_eq!(Removed.Dead, 1);

	assert_eq!(Removed.Snapshot.Entries, 0);

	assert!(Removed.Objects_Removed >= 1);

	let Metadata =
		Hosted::Cache::Metadata::Read(Manager.Root()).expect("metadata");

	assert_eq!(Metadata.Label, "stage-cache");

	assert!(Metadata.Collects >= 1);

	assert!(Metadata.Last_Evicted >= 1);

	assert!(Metadata.Last_Objects_Removed >= 1);

	assert_eq!(Metadata.Entries, 0);

	assert_eq!(Metadata.Objects, 0);

	let Usage = Hosted::Cache::Usage::Scan(Manager.Root());

	assert_eq!(Usage.Entries, 0);

	assert_eq!(Usage.Objects, 0);

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Cache::Manager::Manager;
use Hosted::Stage::Cache::{
	Collect_With_Dead,
	Identity,
	Marker,
	Output,
	Record,
};
