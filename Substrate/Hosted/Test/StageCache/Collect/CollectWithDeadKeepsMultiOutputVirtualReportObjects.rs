//! # Hosted::Test::StageCache::Collect::CollectWithDeadKeepsMultiOutputVirtualReportObjects: multi-output virtual report objects retained
//!
//! ## Contract
//!
//! - `Fn`: a two-output scenario-style marker (pass virtual row +
//!   `ScenarioReport` virtual row) keeps its stored report object through
//!   `Collect` and through leased/Keep `Collect_With_Dead` passes, then evicts
//!   the marker and sweeps the report object after lease release and without
//!   Keep.

/// Multi-output virtual report objects survive collection and dead passes
/// until eviction.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = crate::Harness::Temporary::Fn("collect-dead-multi-output");

	let Manager = Manager::New(
		Root.join("cache"),
		Policy::Persistent().With_Limits(crate::Harness::ZeroGraceLimits::Fn()),
	);

	let Report_Bytes = b"scenario report object";

	let Report_Digest = Hosted::Digest::Bytes::Fn(Report_Bytes);

	assert!(Store_Object(&Manager, &Report_Digest, Report_Bytes));

	let Identity =
		Identity::New("maintain-test", "scenario:hosted-probe", "generator/1")
			.With_Input("input-a")
			.With_Configuration("configuration-a");

	let Outputs = vec![
		Output {
			At: Hosted::Derivation::Output_Identity_At(
				"Verification.Maintain.Test.scenario:hosted-probe",
			),

			Digest: Hosted::Digest::Bytes::Fn(b"pass-row"),
		},
		Output {
			At: Hosted::Derivation::Output_Identity_At(
				"ScenarioReport.scenario:hosted-probe",
			),

			Digest: Report_Digest.clone(),
		},
	];

	let Marker = Marker::New(
		"Maintain.Test",
		&Identity,
		&Digest_Outputs(&Outputs),
		Outputs,
	);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert!(Read_Object(&Manager, &Report_Digest).is_some());

	let Collected = Collect(&Manager, None);

	assert_eq!(Collected.Entries, 1);

	assert!(Read_Object(&Manager, &Report_Digest).is_some());

	let Key = Identity.Key().expect("identity key");

	let Dead = |Entry: &Hosted::Cache::Entry::Entry| {
		Entry.Namespace == "maintain-test"
			&& Entry.Name == "scenario:hosted-probe"
	};

	let Dead_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Dead;

	let Lease = Manager.Lease(&Key).expect("slot lease");

	let Leased = Collect_With_Dead(&Manager, None, Dead_Ref);

	assert_eq!(Leased.Dead, 0);

	assert_eq!(Leased.Snapshot.Entries, 1);

	assert!(Read_Object(&Manager, &Report_Digest).is_some());

	drop(Lease);

	let Kept = Collect_With_Dead(&Manager, Some(&Key), Dead_Ref);

	assert_eq!(Kept.Dead, 0);

	assert_eq!(Kept.Snapshot.Entries, 1);

	assert!(Read_Object(&Manager, &Report_Digest).is_some());

	let Removed = Collect_With_Dead(&Manager, None, Dead_Ref);

	assert_eq!(Removed.Dead, 1);

	assert_eq!(Removed.Snapshot.Entries, 0);

	assert!(
		!Object_Path(&Manager, &Report_Digest)
			.expect("report object path")
			.exists()
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{
	Cache::{Manager::Manager, Policy::CachePolicyRow as Policy},
	Stage::Cache::{
		Collect,
		Collect_With_Dead,
		Digest_Outputs,
		Identity,
		Marker,
		Object_Path,
		Output,
		Read_Object,
		Record,
		Store_Object,
	},
};
