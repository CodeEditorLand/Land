//! # Hosted::Test::StageCache::Probe::ProbeExplainsStaleIdentityFromPreviousMarker: stale identity explained from the previous marker
//!
//! ## Contract
//!
//! - `Fn`: stale input, configuration and generator identities are explained
//!   from the previous marker, and a rewritten slot never lets the old identity
//!   hit.

/// Stale input, configuration and generator identities are explained from the
/// previous marker.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = crate::Harness::Temporary::Fn("stale");

	let At = Root.join("output.txt");

	std::fs::write(&At, b"first").expect("write output");

	let Digest = Hosted::Digest::File::Fn(&At).expect("digest output");

	let Manager = crate::Harness::ManagerOf::Fn(&Root);

	let Base = crate::Harness::IdentityOf::Fn(
		"generator/1",
		"input-a",
		"configuration-a",
	);

	let Marker = crate::Harness::MarkerOf::Fn(
		&Base,
		vec![crate::Harness::OutputAt::Fn(&At, &Digest)],
	);

	assert!(Record(&Manager, &Root, &Base, &Marker));

	let Input_Changed = Probe(
		&Manager,
		&crate::Harness::IdentityOf::Fn(
			"generator/1",
			"input-b",
			"configuration-a",
		),
		Files_Current,
	);

	assert_eq!(Input_Changed.Why(), Why_Rebuilt::Input_Changed);

	let Configuration_Changed = Probe(
		&Manager,
		&crate::Harness::IdentityOf::Fn(
			"generator/1",
			"input-a",
			"configuration-b",
		),
		Files_Current,
	);

	assert_eq!(Configuration_Changed.Why(), Why_Rebuilt::Configuration_Changed);

	let Generator_Changed = Probe(
		&Manager,
		&crate::Harness::IdentityOf::Fn(
			"generator/2",
			"input-a",
			"configuration-a",
		),
		Files_Current,
	);

	assert_eq!(Generator_Changed.Why(), Why_Rebuilt::Generator_Changed);

	// Rewriting the slot with the newer generator never lets the old identity
	// hit: it stays stale and is explained from the new marker.
	let Newer = crate::Harness::IdentityOf::Fn(
		"generator/2",
		"input-a",
		"configuration-a",
	);

	let Newer_Marker = crate::Harness::MarkerOf::Fn(
		&Newer,
		vec![crate::Harness::OutputAt::Fn(&At, &Digest)],
	);

	assert!(Record(&Manager, &Root, &Newer, &Newer_Marker));

	assert!(Probe(&Manager, &Newer, Files_Current).Is_Hit());

	let Stale_Base = Probe(&Manager, &Base, Files_Current);

	assert!(!Stale_Base.Is_Hit());

	assert_eq!(Stale_Base.Why(), Why_Rebuilt::Generator_Changed);

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{
	Cache::Manager::Manager,
	Stage::{
		Cache::{Files_Current, Marker, Probe, Record},
		Why_Rebuilt,
	},
};
