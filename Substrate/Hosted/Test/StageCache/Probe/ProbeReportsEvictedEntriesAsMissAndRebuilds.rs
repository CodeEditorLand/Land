//! # Hosted::Test::StageCache::Probe::ProbeReportsEvictedEntriesAsMissAndRebuilds: evicted entries miss and rebuild
//!
//! ## Contract
//!
//! - `Fn`: explicit eviction, clear and capacity collection make the stage
//!   miss; a re-record hits again.

/// Evicted entries miss and a re-record hits again.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = crate::Harness::Temporary::Fn("evict");

	let At = Root.join("output.txt");

	std::fs::write(&At, b"first").expect("write output");

	let Digest = Hosted::Digest::File::Fn(&At).expect("digest output");

	let Manager = crate::Harness::ManagerOf::Fn(&Root);

	let Identity = crate::Harness::IdentityOf::Fn(
		"generator/1",
		"input-a",
		"configuration-a",
	);

	let Marker = crate::Harness::MarkerOf::Fn(
		&Identity,
		vec![crate::Harness::OutputAt::Fn(&At, &Digest)],
	);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	let Key = Identity.Key().expect("identity key");

	assert_eq!(Manager.Evict(&Key), Evict::Removed);

	let Evicted = Probe(&Manager, &Identity, Files_Current);

	assert!(!Evicted.Is_Hit());

	assert_eq!(Evicted.Why(), Why_Rebuilt::Cold);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	let Cleared = Manager.Clear();

	assert_eq!(Cleared.Cleared, 1);

	assert_eq!(Cleared.Entries, 0);

	let Cleared_Decision = Probe(&Manager, &Identity, Files_Current);

	assert!(!Cleared_Decision.Is_Hit());

	assert_eq!(Cleared_Decision.Why(), Why_Rebuilt::Cold);

	// Capacity collection evicts the oldest stage slot; the newest stays hit.
	let mut Limits = Hosted::Cache::Limits::Limits::default();

	Limits.Max_Entries = 1;

	Limits.Max_Age = None;

	Limits.Max_Bytes = None;

	let Capacity = Manager::New(
		Root.join("capacity"),
		Policy::Persistent().With_Limits(Limits),
	);

	let First = Identity::New("test-stage", "first", "generator/1")
		.With_Input("input-a")
		.With_Configuration("configuration-a");

	let Second = Identity::New("test-stage", "second", "generator/1")
		.With_Input("input-a")
		.With_Configuration("configuration-a");

	let First_Marker = crate::Harness::MarkerOf::Fn(
		&First,
		vec![crate::Harness::OutputAt::Fn(&At, &Digest)],
	);

	let Second_Marker = crate::Harness::MarkerOf::Fn(
		&Second,
		vec![crate::Harness::OutputAt::Fn(&At, &Digest)],
	);

	Capacity
		.Write_At(&First.Key().expect("first key"), &First_Marker, 1_000)
		.expect("write first stage");

	Capacity
		.Write_At(&Second.Key().expect("second key"), &Second_Marker, 2_000)
		.expect("write second stage");

	let After = Capacity.Collect_At(3_000);

	assert_eq!(After.Entries, 1);

	assert_eq!(After.Evicted, 1);

	let Evicted_First = Probe(&Capacity, &First, Files_Current);

	assert!(!Evicted_First.Is_Hit());

	assert_eq!(Evicted_First.Why(), Why_Rebuilt::Cold);

	assert!(Probe(&Capacity, &Second, Files_Current).Is_Hit());

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{
	Cache::{
		Manager::{Evict, Manager},
		Policy::CachePolicyRow as Policy,
	},
	Stage::{
		Cache::{Files_Current, Identity, Marker, Probe, Record},
		Why_Rebuilt,
	},
};
