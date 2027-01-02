//! # Hosted::Test::StageCache::Collect::CollectRemovesOrphanObjectsAndRespectsLeases: orphan objects removed and leases respected
//!
//! ## Contract
//!
//! - `Fn`: a leased entry refuses eviction and keeps its object referenced
//!   through `Collect`; after the lease drops, over-cap collection evicts the
//!   entry and its orphan object.

/// Over-cap collection removes orphan objects only after leases drop.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = crate::Harness::Temporary::Fn("collect");

	let At = Root.join("output.txt");

	std::fs::write(&At, b"content").expect("write output");

	let Digest = Hosted::Digest::File::Fn(&At).expect("digest output");

	let Limits = Hosted::Cache::Limits::Limits {
		Max_Entries: 0,

		Max_Age: None,

		Max_Bytes: Some(1),

		Temp_Grace: Duration::ZERO,
		..Hosted::Cache::Limits::Limits::default()
	};

	let Manager = Manager::New(
		Root.join("cache"),
		Policy::Persistent().With_Limits(Limits),
	);

	let Identity = crate::Harness::IdentityOf::Fn(
		"generator/1",
		"input-a",
		"configuration-a",
	);

	let Marker = crate::Harness::MarkerOf::Fn(
		&Identity,
		vec![crate::Harness::OutputAt::Fn(&At, &Digest)],
	);

	// Record writes the marker and object, then collects; the just-recorded
	// slot is protected from the 1-byte object cap.
	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert!(Manager.Root().join(Objects_Directory).join(&Digest).is_file());

	let Key = Identity.Key().expect("identity key");

	// A leased entry refuses eviction and keeps its object referenced.
	let Lease = Manager.Lease(&Key).expect("slot lease");

	assert_eq!(Manager.Evict(&Key), Evict::Refused_Leased);

	let Collected = Collect(&Manager, None);

	assert_eq!(Collected.Entries, 1);

	assert!(Manager.Root().join(Objects_Directory).join(&Digest).is_file());

	drop(Lease);

	// Unleased over-cap collection evicts the entry and its orphan object.
	let Collected = Collect(&Manager, None);

	assert_eq!(Collected.Entries, 0);

	assert!(!Manager.Root().join(Objects_Directory).join(&Digest).exists());

	assert!(!Probe(&Manager, &Identity, Files_Current).Is_Hit());

	let _ = std::fs::remove_dir_all(&Root);
}

use std::time::Duration;

use Hosted::{
	Cache::{
		Manager::{Evict, Manager},
		Policy::CachePolicyRow as Policy,
	},
	Stage::Cache::{
		Collect,
		Files_Current,
		Identity,
		Marker,
		Objects_Directory,
		Probe,
		Record,
	},
};
