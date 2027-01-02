//! # Hosted::Test::StageCache::Probe::ProbeReportsMissingCorruptOutputsAndPartialRegeneration: missing, corrupt and partial-regeneration outputs
//!
//! ## Contract
//!
//! - `Fn`: removing, corrupting or replacing a declared output with a directory
//!   misses; a partial regeneration recorded with an empty digest for a missing
//!   output misses; `Files_Current(&[])` and an empty recorded list are
//!   `Missing`.

/// Missing, corrupt and partially regenerated outputs miss and empty sets
/// stay `Missing`.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = crate::Harness::Temporary::Fn("partial");

	let First = Root.join("first.txt");

	let Second = Root.join("second.txt");

	std::fs::write(&First, b"alpha").expect("write first output");

	std::fs::write(&Second, b"beta").expect("write second output");

	let First_Digest = Hosted::Digest::File::Fn(&First).expect("digest first");

	let Second_Digest =
		Hosted::Digest::File::Fn(&Second).expect("digest second");

	let Manager = crate::Harness::ManagerOf::Fn(&Root);

	let Identity = crate::Harness::IdentityOf::Fn(
		"generator/1",
		"input-a",
		"configuration-a",
	);

	let Outputs = vec![
		crate::Harness::OutputAt::Fn(&First, &First_Digest),
		crate::Harness::OutputAt::Fn(&Second, &Second_Digest),
	];

	let Marker = crate::Harness::MarkerOf::Fn(&Identity, Outputs);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	// Missing one declared output is a miss, never a hit on the surviving one.
	std::fs::remove_file(&Second).expect("remove second output");

	let Missing = Probe(&Manager, &Identity, Files_Current);

	assert!(!Missing.Is_Hit());

	assert_eq!(Missing.Cache(), Cache_Status::Miss);

	assert_eq!(Missing.Why(), Why_Rebuilt::Output_Missing);

	std::fs::write(&Second, b"beta").expect("restore second output");

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	// Corrupt bytes in a declared output are a changed output.
	std::fs::write(&Second, b"BETA").expect("corrupt second output");

	let Changed = Probe(&Manager, &Identity, Files_Current);

	assert!(!Changed.Is_Hit());

	assert_eq!(Changed.Why(), Why_Rebuilt::Output_Changed);

	// A directory at a declared output path is missing, not current.
	std::fs::remove_file(&First).expect("remove first output");

	std::fs::create_dir(&First).expect("directory at first output");

	let Directory = Probe(&Manager, &Identity, Files_Current);

	assert!(!Directory.Is_Hit());

	assert_eq!(Directory.Why(), Why_Rebuilt::Output_Missing);

	std::fs::remove_dir(&First).expect("remove output directory");

	std::fs::write(&First, b"alpha").expect("restore first output");

	// A partial regeneration recorded with an empty digest for the missing
	// output must miss instead of omitting the declaration.
	std::fs::remove_file(&Second).expect("remove second output again");

	let Sentinel = vec![
		crate::Harness::OutputAt::Fn(&First, &First_Digest),
		Output {
			At: Second.to_string_lossy().into_owned(),

			Digest: String::new(),
		},
	];

	let Sentinel_Marker = crate::Harness::MarkerOf::Fn(&Identity, Sentinel);

	assert!(Record(&Manager, &Root, &Identity, &Sentinel_Marker));

	let Sentinel_Decision = Probe(&Manager, &Identity, Files_Current);

	assert!(!Sentinel_Decision.Is_Hit());

	assert_eq!(Sentinel_Decision.Why(), Why_Rebuilt::Output_Missing);

	// An empty recorded output list proves nothing and is missing for both
	// the plain-file checker and the probe.
	assert_eq!(Files_Current(&[]), Output_State::Missing);

	// Recording the original two-output marker while the second output is
	// absent still misses, and recreating the output restores the hit.
	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert_eq!(
		Probe(&Manager, &Identity, Files_Current).Why(),
		Why_Rebuilt::Output_Missing
	);

	std::fs::write(&Second, b"beta").expect("recreate second output");

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{
	Cache::Manager::Manager,
	Stage::{
		Cache::{
			Files_Current,
			Identity,
			Marker,
			Output,
			Output_State,
			Probe,
			Record,
		},
		Cache_Status,
		Why_Rebuilt,
	},
};
