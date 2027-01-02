//! # Hosted::Test::StageCache::Collect::CollectWithDeadRespectsLeaseAndKeepTogether: leases and Keep protect dead entries together
//!
//! ## Contract
//!
//! - `Fn`: three entries all matching the Dead predicate; a held lease and
//!   `Keep` protect their two slots while the third is removed with its
//!   zero-grace object; releasing the lease lets the next kept pass remove the
//!   formerly leased slot, and an unkept pass removes the final kept
//!   slot/object.

/// Leases and `Keep` protect dead slots together and removal proceeds once
/// released.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = crate::Harness::Temporary::Fn("collect-dead-lease-keep");

	let Manager = Manager::New(
		Root.join("cache"),
		Policy::Persistent().With_Limits(crate::Harness::ZeroGraceLimits::Fn()),
	);

	let Record_Entry =
		|Name: &str, Generator: &str, File: &str, Bytes: &[u8]| {
			let At = Root.join(File);

			std::fs::write(&At, Bytes).expect("write entry output");

			let Digest = Hosted::Digest::File::Fn(&At).expect("entry digest");

			let Identity = Identity::New("test-stage", Name, Generator)
				.With_Input(Name)
				.With_Configuration("config");

			let Marker = crate::Harness::MarkerOf::Fn(
				&Identity,
				vec![crate::Harness::OutputAt::Fn(&At, &Digest)],
			);

			assert!(Record(&Manager, &Root, &Identity, &Marker));

			(Identity, Digest)
		};

	let (Leased_Identity, Leased_Digest) = Record_Entry(
		"leased-slot",
		"generator/leased",
		"leased.txt",
		b"leased",
	);

	let (Kept_Identity, Kept_Digest) =
		Record_Entry("kept-slot", "generator/kept", "kept.txt", b"kept");

	let (_Dead_Identity, Dead_Digest) =
		Record_Entry("dead-slot", "generator/dead", "dead.txt", b"dead");

	let Leased_Key = Leased_Identity.Key().expect("leased key");

	let Kept_Key = Kept_Identity.Key().expect("kept key");

	let Lease = Manager.Lease(&Leased_Key).expect("leased slot lease");

	let Dead = |Entry: &Hosted::Cache::Entry::Entry| {
		Entry.Namespace == "test-stage"
			&& matches!(
				Entry.Name.as_str(),
				"leased-slot" | "kept-slot" | "dead-slot"
			)
	};

	let Dead_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Dead;

	let First = Collect_With_Dead(&Manager, Some(&Kept_Key), Dead_Ref);

	assert_eq!(First.Dead, 1);

	assert_eq!(First.Snapshot.Entries, 2);

	let Entries = Manager.Entries();

	assert!(Entries.iter().any(|Entry| Entry.Name == "leased-slot"));

	assert!(Entries.iter().any(|Entry| Entry.Name == "kept-slot"));

	assert!(!Entries.iter().any(|Entry| Entry.Name == "dead-slot"));

	assert!(Read_Object(&Manager, &Leased_Digest).is_some());

	assert!(Read_Object(&Manager, &Kept_Digest).is_some());

	assert!(
		!Object_Path(&Manager, &Dead_Digest)
			.expect("dead object path")
			.exists()
	);

	drop(Lease);

	let Second = Collect_With_Dead(&Manager, Some(&Kept_Key), Dead_Ref);

	assert_eq!(Second.Dead, 1);

	assert_eq!(Second.Snapshot.Entries, 1);

	let Entries = Manager.Entries();

	assert!(Entries.iter().any(|Entry| Entry.Name == "kept-slot"));

	assert!(!Entries.iter().any(|Entry| Entry.Name == "leased-slot"));

	assert!(
		!Object_Path(&Manager, &Leased_Digest)
			.expect("leased object path")
			.exists()
	);

	assert!(Read_Object(&Manager, &Kept_Digest).is_some());

	let Third = Collect_With_Dead(&Manager, None, Dead_Ref);

	assert_eq!(Third.Dead, 1);

	assert_eq!(Third.Snapshot.Entries, 0);

	assert!(
		!Object_Path(&Manager, &Kept_Digest)
			.expect("kept object path")
			.exists()
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{
	Cache::{Manager::Manager, Policy::CachePolicyRow as Policy},
	Stage::Cache::{
		Collect_With_Dead,
		Identity,
		Marker,
		Object_Path,
		Read_Object,
		Record,
	},
};
