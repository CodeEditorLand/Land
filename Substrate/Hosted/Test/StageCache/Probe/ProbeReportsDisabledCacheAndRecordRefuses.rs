//! # Hosted::Test::StageCache::Probe::ProbeReportsDisabledCacheAndRecordRefuses:
//! disabled cache refuses record
//!
//! ## Contract
//!
//! - `Fn`: with `LAND_REACTOR_BUILD=0` the probe is
//!   `Uncached`/`Cache_Disabled`, `Record` writes nothing and the slot stays
//!   absent.

/// With `LAND_REACTOR_BUILD=0` the probe is `Uncached` and `Record` writes
/// nothing.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = crate::Harness::Temporary::Fn("disabled");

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

	let Saved = std::env::var_os("LAND_REACTOR_BUILD");

	let _Restore = crate::Harness::EnvironmentRestore::Struct {
		Name: "LAND_REACTOR_BUILD",

		Saved: Saved.clone(),
	};

	// SAFETY: every test in this binary holds TestSupport::Serial::Fn and the
	// RAII guard restores the exact previous value before the next test can
	// run.
	unsafe {
		std::env::set_var("LAND_REACTOR_BUILD", "0");
	}

	let Disabled = Probe(&Manager, &Identity, Files_Current);

	assert!(!Disabled.Is_Hit());

	assert_eq!(Disabled.Cache(), Cache_Status::Uncached);

	assert_eq!(Disabled.Why(), Why_Rebuilt::Cache_Disabled);

	assert!(!Record(&Manager, &Root, &Identity, &Marker));

	let Key = Identity.Key().expect("identity key");

	assert_eq!(Manager.Read::<Marker>(&Key), Read::Miss);

	drop(_Restore);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{
	Cache::Manager::{Manager, Read},
	Stage::{
		Cache::{Files_Current, Identity, Marker, Probe, Record},
		Cache_Status,
		Why_Rebuilt,
	},
};
