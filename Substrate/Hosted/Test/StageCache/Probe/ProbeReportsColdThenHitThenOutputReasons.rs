//! # Hosted::Test::StageCache::Probe::ProbeReportsColdThenHitThenOutputReasons:
//! cold miss, recorded hit, changed and missing output reasons
//!
//! ## Contract
//!
//! - `Fn`: cold miss, recorded hit, changed output and missing output are
//!   distinguished.

/// Cold misses, recorded hits, changed outputs and missing outputs are
/// distinguished.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = crate::Harness::Temporary::Fn("probe");

	let At = Root.join("output.txt");

	std::fs::write(&At, b"first").expect("write output");

	let Digest = Hosted::Digest::File::Fn(&At).expect("digest output");

	let Manager = crate::Harness::ManagerOf::Fn(&Root);

	let Identity = crate::Harness::IdentityOf::Fn(
		"generator/1",
		"input-a",
		"configuration-a",
	);

	let First = Probe(&Manager, &Identity, Files_Current);

	assert!(!First.Is_Hit());

	assert_eq!(First.Cache(), Cache_Status::Miss);

	assert_eq!(First.Why(), Why_Rebuilt::Cold);

	let Marker = crate::Harness::MarkerOf::Fn(
		&Identity,
		vec![crate::Harness::OutputAt::Fn(&At, &Digest)],
	);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	let Second = Probe(&Manager, &Identity, Files_Current);

	assert!(Second.Is_Hit());

	assert_eq!(Second.Cache(), Cache_Status::Hit);

	assert_eq!(Second.Why(), Why_Rebuilt::Current);

	std::fs::write(&At, b"second").expect("change output");

	let Third = Probe(&Manager, &Identity, Files_Current);

	assert_eq!(Third.Cache(), Cache_Status::Miss);

	assert_eq!(Third.Why(), Why_Rebuilt::Output_Changed);

	std::fs::remove_file(&At).expect("remove output");

	let Fourth = Probe(&Manager, &Identity, Files_Current);

	assert_eq!(Fourth.Why(), Why_Rebuilt::Output_Missing);

	// A directory at a recorded output path is never a current file output.
	std::fs::create_dir(&At).expect("directory output");

	assert_eq!(
		Probe(&Manager, &Identity, Files_Current).Why(),
		Why_Rebuilt::Output_Missing
	);

	std::fs::remove_dir(&At).expect("remove directory output");

	std::fs::write(&At, b"first").expect("restore output");

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{
	Cache::Manager::Manager,
	Stage::{
		Cache::{Files_Current, Identity, Marker, Probe, Record},
		Cache_Status,
		Why_Rebuilt,
	},
};
