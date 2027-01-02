//! # Hosted::Test::StageCache::Record::RecordRefusesAMarkerFromAnotherIdentity:
//! foreign-identity marker refused
//!
//! ## Contract
//!
//! - `Fn`: a marker built for another identity is refused and never becomes a
//!   hit.

/// A marker built for another identity is refused and never becomes a hit.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = crate::Harness::Temporary::Fn("mismatch");

	let Manager = crate::Harness::ManagerOf::Fn(&Root);

	let Identity = crate::Harness::IdentityOf::Fn(
		"generator/1",
		"input-a",
		"configuration-a",
	);

	let Other = crate::Harness::IdentityOf::Fn(
		"generator/1",
		"input-b",
		"configuration-a",
	);

	let Marker = crate::Harness::MarkerOf::Fn(
		&Other,
		vec![Output {
			At: String::from("output.txt"),
			Digest: String::from("digest"),
		}],
	);

	assert!(!Record(&Manager, &Root, &Identity, &Marker));

	assert!(!Probe(&Manager, &Identity, Files_Current).Is_Hit());

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{
	Cache::Manager::Manager,
	Stage::Cache::{Files_Current, Identity, Marker, Output, Probe, Record},
};
