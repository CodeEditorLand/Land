//! Hosted::Test::StageCache::Probe::ProbeReportsUncacheableIdentity: uncacheable identity
//!
//! ## Contract
//!
//! - `Fn`: an incomplete or unsafe identity is uncacheable and never
//!   recorded.

/// An incomplete or unsafe identity is uncacheable and never recorded.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = crate::Harness::Temporary::Fn("uncacheable");

	let Manager = crate::Harness::ManagerOf::Fn(&Root);

	let Incomplete = Identity::New("test-stage", "slot", "generator/1")
		.With_Input("input-a");

	assert!(!Incomplete.Valid());

	let Decision = Probe(&Manager, &Incomplete, Files_Current);

	assert!(!Decision.Is_Hit());

	assert_eq!(Decision.Cache(), Cache_Status::Miss);

	assert_eq!(Decision.Why(), Why_Rebuilt::Uncacheable);

	assert!(!Record(
		&Manager,
		&Root,
		&Incomplete,
		&Marker::New("Test.Stage", &Incomplete, "digest", Vec::new()),
	));

	let Bad_Namespace = Identity::New("Bad/Namespace", "slot", "generator/1")
		.With_Input("input-a")
		.With_Configuration("configuration-a");

	assert_eq!(
		Probe(&Manager, &Bad_Namespace, Files_Current).Why(),
		Why_Rebuilt::Uncacheable
	);

	let Bad_Name = Identity::New("test-stage", "slot\0bad", "generator/1")
		.With_Input("input-a")
		.With_Configuration("configuration-a");

	assert_eq!(
		Probe(&Manager, &Bad_Name, Files_Current).Why(),
		Why_Rebuilt::Uncacheable
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Cache::Manager::Manager;
use Hosted::Stage::{
	Cache::{
		Files_Current,
		Identity,
		Marker,
		Probe,
		Record,
	},
	Cache_Status,
	Why_Rebuilt,
};
