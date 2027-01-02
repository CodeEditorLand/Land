//! Hosted::Test::StageCache::Probe::ProbeReportsInterruptedWriteAndIgnoresTempSiblings: interrupted writes and temp siblings
//!
//! ## Contract
//!
//! - `Fn`: a stale manager temp sibling is ignored by a hit and swept by
//!   collection; an absent or truncated entry is a miss that `Record` heals;
//!   a partial sibling output never hides a missing recorded output.

/// Interrupted writes and temp siblings miss, heal and never hide a missing
/// output.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = crate::Harness::Temporary::Fn("interrupted");

	let At = Root.join("output.txt");

	std::fs::write(&At, b"first").expect("write output");

	let Digest = Hosted::Digest::File::Fn(&At).expect("digest output");

	let Manager = Manager::New(
		Root.join("cache"),
		Policy::Persistent().With_Limits(crate::Harness::ZeroGraceLimits::Fn()),
	);

	let Identity = crate::Harness::IdentityOf::Fn("generator/1", "input-a", "configuration-a");

	let Marker = crate::Harness::MarkerOf::Fn(&Identity, vec![crate::Harness::OutputAt::Fn(&At, &Digest)]);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	let Key = Identity.Key().expect("identity key");

	let Entry = Root.join("cache").join(Key.Relative_Path());

	let Parent = Entry.parent().expect("entry parent").to_path_buf();

	let Temp_Entry = Parent.join(format!(
		"{}interrupted.tmp",
		Hosted::Cache::Manager::Temp_Prefix
	));

	// A stale temp sibling from an interrupted write is ignored by the hit and
	// removed by guarded collection while the published entry survives.
	std::fs::write(&Temp_Entry, b"{\"partial\":").expect("write temp sibling");

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	let Collected = Manager.Collect();

	assert_eq!(Collected.Temps_Removed, 1);

	assert!(!Temp_Entry.exists());

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	// An interrupted publish that never renamed the temp leaves no entry: the
	// stage is cold and the stale temp is collected.
	std::fs::remove_file(&Entry).expect("remove published entry");

	std::fs::write(&Temp_Entry, b"partial").expect("write temp sibling");

	let Absent = Probe(&Manager, &Identity, Files_Current);

	assert!(!Absent.Is_Hit());

	assert_eq!(Absent.Cache(), Cache_Status::Miss);

	assert_eq!(Absent.Why(), Why_Rebuilt::Cold);

	let _ = Manager.Collect();

	assert!(!Temp_Entry.exists());

	// A truncated target entry is corrupt and misses; recording heals it.
	assert!(Record(&Manager, &Root, &Identity, &Marker));

	std::fs::write(&Entry, b"{\"Schema\":\"land.stage-cache/1\"")
		.expect("truncate entry");

	let Truncated = Probe(&Manager, &Identity, Files_Current);

	assert!(!Truncated.Is_Hit());

	assert_eq!(Truncated.Why(), Why_Rebuilt::Cold);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	// A partial sibling output write never hides a missing recorded output.
	let Output_Temp = Root.join("output.txt.tmp");

	std::fs::write(&Output_Temp, b"partial").expect("write partial output");

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	std::fs::remove_file(&At).expect("remove recorded output");

	let Missing = Probe(&Manager, &Identity, Files_Current);

	assert!(!Missing.Is_Hit());

	assert_eq!(Missing.Why(), Why_Rebuilt::Output_Missing);

	std::fs::remove_file(&Output_Temp).expect("remove partial output");

	std::fs::write(&At, b"first").expect("restore output");

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Cache::{
	Manager::Manager,
	Policy::CachePolicyRow as Policy,
};
use Hosted::Stage::{
	Cache::{
		Collect,
		Files_Current,
		Identity,
		Marker,
		Probe,
		Record,
	},
	Cache_Status,
	Why_Rebuilt,
};
