//! Hosted::Test::StageCache::Collect::CollectWithDeadRespectsLeasesKeepAndVirtualReportObjectRetention: leases, Keep and virtual report object retention
//!
//! ## Contract
//!
//! - `Fn`: a verification report marker with a virtual report output keeps
//!   its report object alive through `Collect`; a `Collect_With_Dead`
//!   predicate refuses a leased slot and a `Keep` slot, then evicts the
//!   unleased/unkept marker and sweeps the now-unreferenced report object
//!   with zero temp grace.

/// Leased and kept slots retain virtual report objects until dead eviction.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = crate::Harness::Temporary::Fn("collect-dead-verification");

	let Manager = Manager::New(
		Root.join("cache"),
		Policy::Persistent().With_Limits(crate::Harness::ZeroGraceLimits::Fn()),
	);

	let Report_Bytes = b"verification report object";

	let Report_Digest = Hosted::Digest::Bytes::Fn(Report_Bytes);

	assert!(Store_Object(&Manager, &Report_Digest, Report_Bytes));

	let Identity =
		Identity::New("maintain-validate", "Validator_Report", "generator/1")
			.With_Input("input-a")
			.With_Configuration("configuration-a");

	let Outputs = vec![Output {
		At: Hosted::Derivation::Output_Identity_At(
			"VerificationReport.Maintain.Validate.Validator_Report",
		),

		Digest: Report_Digest.clone(),
	}];

	let Marker = Marker::New(
		"Maintain.Validate",
		&Identity,
		&Digest_Outputs(&Outputs),
		Outputs,
	);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert!(
		Object_Path(&Manager, &Report_Digest)
			.expect("report object path")
			.is_file()
	);

	let Collected = Collect(&Manager, None);

	assert_eq!(Collected.Entries, 1);

	assert!(Read_Object(&Manager, &Report_Digest).is_some());

	let Key = Identity.Key().expect("identity key");

	let Dead = |Entry: &Hosted::Cache::Entry::Entry| {
		Entry.Namespace == "maintain-validate"
			&& Entry.Name == "Validator_Report"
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

use Hosted::Cache::{
	Manager::Manager,
	Policy::CachePolicyRow as Policy,
};
use Hosted::Stage::Cache::{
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
};
