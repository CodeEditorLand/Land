//! # Hosted::Test::StageCache::Collect::CollectWithDeadKeepSlotDoesNotBlockOtherDeadEntries: Keep protects only its slot among dead entries
//!
//! ## Contract
//!
//! - `Fn`: with two entries whose Dead predicate is true, `Keep` protects only
//!   the kept slot; the other dead entry and its zero-grace object are removed,
//!   and the kept entry/object survive until a later unkept
//!   `Collect_With_Dead`.

/// `Keep` protects its slot while other dead entries are removed.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = crate::Harness::Temporary::Fn("collect-dead-keep-other");

	let Manager = Manager::New(
		Root.join("cache"),
		Policy::Persistent().With_Limits(crate::Harness::ZeroGraceLimits::Fn()),
	);

	let At_A = Root.join("kept.txt");

	std::fs::write(&At_A, b"kept output").expect("write kept output");

	let Digest_A = Hosted::Digest::File::Fn(&At_A).expect("kept digest");

	let Identity_Keep =
		Identity::New("test-stage", "kept-slot", "generator/keep")
			.With_Input("input-a")
			.With_Configuration("configuration-a");

	let Marker_Keep = crate::Harness::MarkerOf::Fn(
		&Identity_Keep,
		vec![crate::Harness::OutputAt::Fn(&At_A, &Digest_A)],
	);

	assert!(Record(&Manager, &Root, &Identity_Keep, &Marker_Keep));

	let At_B = Root.join("dead.txt");

	std::fs::write(&At_B, b"dead output").expect("write dead output");

	let Digest_B = Hosted::Digest::File::Fn(&At_B).expect("dead digest");

	let Identity_Dead =
		Identity::New("test-stage", "dead-slot", "generator/dead")
			.With_Input("input-b")
			.With_Configuration("configuration-b");

	let Marker_Dead = crate::Harness::MarkerOf::Fn(
		&Identity_Dead,
		vec![crate::Harness::OutputAt::Fn(&At_B, &Digest_B)],
	);

	assert!(Record(&Manager, &Root, &Identity_Dead, &Marker_Dead));

	let Keep_Key = Identity_Keep.Key().expect("keep key");

	let Dead = |Entry: &Hosted::Cache::Entry::Entry| {
		Entry.Namespace == "test-stage"
			&& (Entry.Name == "kept-slot" || Entry.Name == "dead-slot")
	};

	let Dead_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Dead;

	let Removed = Collect_With_Dead(&Manager, Some(&Keep_Key), Dead_Ref);

	assert_eq!(Removed.Dead, 1);

	assert_eq!(Removed.Snapshot.Entries, 1);

	let Entries = Manager.Entries();

	assert!(Entries.iter().any(|Entry| Entry.Name == "kept-slot"));

	assert!(!Entries.iter().any(|Entry| Entry.Name == "dead-slot"));

	assert!(Read_Object(&Manager, &Digest_A).is_some());

	assert!(
		!Object_Path(&Manager, &Digest_B).expect("dead object path").exists()
	);

	let All = Collect_With_Dead(&Manager, None, Dead_Ref);

	assert_eq!(All.Dead, 1);

	assert_eq!(All.Snapshot.Entries, 0);

	assert!(
		!Object_Path(&Manager, &Digest_A).expect("kept object path").exists()
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{
	Cache::{Manager::Manager, Policy::CachePolicyRow as Policy},
	Stage::Cache::{
		Collect_With_Dead,
		Identity,
		Object_Path,
		Read_Object,
		Record,
	},
};
