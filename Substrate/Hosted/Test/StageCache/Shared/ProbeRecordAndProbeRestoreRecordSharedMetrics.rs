//! # Hosted::Test::StageCache::Shared::ProbeRecordAndProbeRestoreRecordSharedMetrics: shared cache metrics across probe, record and restore
//!
//! ## Contract
//!
//! - `Fn`: `Record` writes shared `Writes`, a probe hit writes `Hits`, a
//!   missing-output miss writes `Misses`, a `Probe_Restore` repair writes
//!   `Repairs`, a corrupt entry writes `Corrupt` and `Misses`, and with
//!   `LAND_REACTOR_BUILD=0` the probe is `Uncached` and writes `Skips`.

/// Probe, record, restore and the disabled cache share the process-local
/// metrics.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = crate::Harness::Temporary::Fn("shared-metrics");

	std::fs::create_dir_all(&Root).expect("root");

	let Manager = Manager::New(
		Root.join("cache"),
		Policy::Persistent().With_Limits(crate::Harness::ZeroGraceLimits::Fn()),
	);

	let Identity = crate::Harness::IdentityOf::Fn(
		"generator/1",
		"input-a",
		"configuration-a",
	);

	let At = "output.txt";

	let Content = b"shared metrics output\n";

	std::fs::write(Root.join(At), Content).expect("output");

	let Digest = Hosted::Digest::Bytes::Fn(Content);

	let Outputs = vec![Output { At: At.to_string(), Digest }];

	let Marker = crate::Harness::MarkerOf::Fn(&Identity, Outputs);

	let Before = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	let After_Record = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(After_Record.Writes >= Before.Writes + 1);

	let Hit =
		Probe(&Manager, &Identity, |Outputs| Files_Current_At(&Root, Outputs));

	assert!(Hit.Is_Hit());

	let After_Hit = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(After_Hit.Hits >= Before.Hits + 1);

	std::fs::remove_file(Root.join(At)).expect("remove output");

	let Miss =
		Probe(&Manager, &Identity, |Outputs| Files_Current_At(&Root, Outputs));

	assert_eq!(Miss.Why(), Why_Rebuilt::Output_Missing);

	let After_Miss = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(After_Miss.Misses >= Before.Misses + 1);

	let Restored = Probe_Restore(&Manager, &Root, &Identity, |Outputs| {
		Files_Current_At(&Root, Outputs)
	});

	assert!(Restored.Is_Hit());

	let After_Restore = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(After_Restore.Repairs >= Before.Repairs + 1);

	assert_eq!(Files_Current_At(&Root, &Marker.Outputs), Output_State::Current);

	let Key = Identity.Key().expect("identity key");

	std::fs::write(Manager.Root().join(Key.Relative_Path()), b"corrupt entry")
		.expect("corrupt entry");

	let Before_Corrupt = Hosted::Cache::Metrics::Shared().Snapshot();

	let Corrupt =
		Probe(&Manager, &Identity, |Outputs| Files_Current_At(&Root, Outputs));

	assert!(!Corrupt.Is_Hit());

	assert_eq!(Corrupt.Why(), Why_Rebuilt::Cold);

	let After_Corrupt = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(After_Corrupt.Corrupt >= Before_Corrupt.Corrupt + 1);

	assert!(After_Corrupt.Misses >= Before_Corrupt.Misses + 1);

	let Saved = std::env::var_os("LAND_REACTOR_BUILD");

	let _Restore = crate::Harness::EnvironmentRestore::Struct {
		Name: "LAND_REACTOR_BUILD",
		Saved,
	};

	// SAFETY: every test in this binary holds TestSupport::Serial::Fn and the
	// RAII guard restores the exact previous value before the next test can
	// run.
	unsafe {
		std::env::set_var("LAND_REACTOR_BUILD", "0");
	}

	let Before_Skip = Hosted::Cache::Metrics::Shared().Snapshot();

	let Disabled =
		Probe(&Manager, &Identity, |Outputs| Files_Current_At(&Root, Outputs));

	assert_eq!(Disabled.Cache(), Cache_Status::Uncached);

	let After_Skip = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(After_Skip.Skips >= Before_Skip.Skips + 1);

	drop(_Restore);

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{
	Cache::{Manager::Manager, Policy::CachePolicyRow as Policy},
	Stage::{
		Cache::{
			Files_Current_At,
			Identity,
			Marker,
			Output,
			Output_State,
			Probe,
			Probe_Restore,
			Record,
		},
		Cache_Status,
		Why_Rebuilt,
	},
};
