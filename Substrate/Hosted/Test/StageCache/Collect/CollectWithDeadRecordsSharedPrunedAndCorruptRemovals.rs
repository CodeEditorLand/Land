//! Hosted::Test::StageCache::Collect::CollectWithDeadRecordsSharedPrunedAndCorruptRemovals: shared pruned and corrupt removal metrics
//!
//! ## Contract
//!
//! - `Fn`: one dead slot and one corrupt slot are evicted together (`Dead ==
//!   1`, `Corrupt_Removed == 1`, `Snapshot.Entries == 0`, `Objects_Removed >=
//!   2`) and shared `Evicted`, `Corrupt_Removed` and `Pruned` metrics record
//!   both.

/// Dead and corrupt slots are evicted together and share the removal metrics.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = crate::Harness::Temporary::Fn("collect-shared-pruned");

	std::fs::create_dir_all(&Root).expect("root");

	let Manager = Manager::New(
		Root.join("cache"),
		Policy::Persistent().With_Limits(crate::Harness::ZeroGraceLimits::Fn()),
	);

	let Identity_A = Identity::New("test-stage", "slot-a", "generator/1")
		.With_Input("input-a")
		.With_Configuration("configuration-a");

	let Identity_B = Identity::New("test-stage", "slot-b", "generator/1")
		.With_Input("input-b")
		.With_Configuration("configuration-a");

	let At_A = "a.txt";

	let At_B = "b.txt";

	let Content_A = b"pruned output a\n";

	let Content_B = b"corrupt output b\n";

	std::fs::write(Root.join(At_A), Content_A).expect("a");

	std::fs::write(Root.join(At_B), Content_B).expect("b");

	let Outputs_A = vec![Output {
		At: At_A.to_string(),

		Digest: Hosted::Digest::Bytes::Fn(Content_A),
	}];

	let Outputs_B = vec![Output {
		At: At_B.to_string(),

		Digest: Hosted::Digest::Bytes::Fn(Content_B),
	}];

	let Marker_A = crate::Harness::MarkerOf::Fn(&Identity_A, Outputs_A);

	let Marker_B = crate::Harness::MarkerOf::Fn(&Identity_B, Outputs_B);

	assert!(Record(&Manager, &Root, &Identity_A, &Marker_A));

	assert!(Record(&Manager, &Root, &Identity_B, &Marker_B));

	let Key_B = Identity_B.Key().expect("b key");

	std::fs::write(
		Manager.Root().join(Key_B.Relative_Path()),
		b"corrupt entry",
	)
	.expect("corrupt entry");

	let Before = Hosted::Cache::Metrics::Shared().Snapshot();

	let Dead = |Entry: &Hosted::Cache::Entry::Entry| {
		Entry.Namespace == "test-stage" && Entry.Name == "slot-a"
	};

	let Dead_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Dead;

	let Report = Collect_With_Dead(&Manager, None, Dead_Ref);

	assert_eq!(Report.Dead, 1);

	assert_eq!(Report.Corrupt_Removed, 1);

	assert_eq!(Report.Snapshot.Entries, 0);

	assert!(Report.Objects_Removed >= 2);

	let After = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(After.Evicted >= Before.Evicted + 2);

	assert!(After.Corrupt_Removed >= Before.Corrupt_Removed + 1);

	assert!(After.Pruned >= Before.Pruned + Report.Pruned);

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Cache::{
	Manager::Manager,
	Policy::CachePolicyRow as Policy,
};
use Hosted::Stage::Cache::{
	Collect_With_Dead,
	Identity,
	Output,
	Record,
};
