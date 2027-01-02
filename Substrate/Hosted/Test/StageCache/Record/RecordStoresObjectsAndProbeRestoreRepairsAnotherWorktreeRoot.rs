//! # Hosted::Test::StageCache::Record::RecordStoresObjectsAndProbeRestoreRepairsAnotherWorktreeRoot: content-addressed objects and worktree repair
//!
//! ## Contract
//!
//! - `Fn`: `Record` stores verified content-addressed objects; a second
//!   worktree root with a missing output misses on `Probe` and is repaired to a
//!   `Hit` by `Probe_Restore`; a corrupt object never restores, and
//!   re-recording heals it; `Store_Object` refuses non-canonical digests and
//!   mismatched bytes.

/// Content-addressed objects are stored and repaired across worktree roots.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Base = crate::Harness::Temporary::Fn("restore");

	let Workspace = Base.join("Workspace");

	let First_Root = Workspace.join("First");

	let Second_Root = Workspace.join("Second");

	std::fs::create_dir_all(&First_Root).expect("first root");

	std::fs::create_dir_all(&Second_Root).expect("second root");

	std::fs::write(Workspace.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.expect("workspace manifest");

	let At = "Element/Common/Generated.ts";

	let Content = b"export const Generated: number = 1;\n";

	let First_Output = First_Root.join(At);

	std::fs::create_dir_all(First_Output.parent().expect("output parent"))
		.expect("output directory");

	std::fs::write(&First_Output, Content).expect("write output");

	let Digest = Hosted::Digest::Bytes::Fn(Content);

	let Manager = Hosted::Stage::Cache::Manager_Of(&First_Root);

	let Other = Hosted::Stage::Cache::Manager_Of(&Second_Root);

	assert_eq!(Manager.Root(), Other.Root());

	let Identity = crate::Harness::IdentityOf::Fn(
		"generator/1",
		"input-a",
		"configuration-a",
	);

	let Outputs = vec![Output { At: At.to_string(), Digest: Digest.clone() }];

	let Marker = crate::Harness::MarkerOf::Fn(&Identity, Outputs);

	assert!(Record(&Manager, &First_Root, &Identity, &Marker));

	assert_eq!(
		Read_Object(&Manager, &Digest).as_deref(),
		Some(Content.as_slice())
	);

	assert!(Manager.Root().join(Objects_Directory).join(&Digest).is_file());

	let Second_Output = Second_Root.join(At);

	assert_eq!(
		Files_Current_At(&Second_Root, &Marker.Outputs),
		Output_State::Missing
	);

	let Missing = Probe(&Other, &Identity, |Outputs| {
		Files_Current_At(&Second_Root, Outputs)
	});

	assert_eq!(Missing.Why(), Why_Rebuilt::Output_Missing);

	let Restored = Probe_Restore(&Other, &Second_Root, &Identity, |Outputs| {
		Files_Current_At(&Second_Root, Outputs)
	});

	assert!(Restored.Is_Hit());

	assert_eq!(
		std::fs::read(&Second_Output).expect("restored output"),
		Content
	);

	// A corrupt object never restores and never hits.
	std::fs::write(
		Manager.Root().join(Objects_Directory).join(&Digest),
		b"poisoned",
	)
	.expect("corrupt object");

	std::fs::remove_file(&Second_Output).expect("remove restored output");

	assert_eq!(Read_Object(&Other, &Digest), None);

	let Corrupt = Probe_Restore(&Other, &Second_Root, &Identity, |Outputs| {
		Files_Current_At(&Second_Root, Outputs)
	});

	assert!(!Corrupt.Is_Hit());

	assert_eq!(Corrupt.Why(), Why_Rebuilt::Output_Missing);

	assert!(!Second_Output.exists());

	// Re-recording heals the corrupt object; restore hits again.
	assert!(Record(&Manager, &First_Root, &Identity, &Marker));

	assert!(
		Probe_Restore(&Other, &Second_Root, &Identity, |Outputs| {
			Files_Current_At(&Second_Root, Outputs)
		})
		.Is_Hit()
	);

	assert_eq!(std::fs::read(&Second_Output).expect("healed output"), Content);

	// The object store refuses a non-canonical digest or mismatched bytes.
	assert!(!Store_Object(&Manager, "not-a-digest", Content));

	assert!(!Store_Object(&Manager, &Digest, b"other"));

	let _ = std::fs::remove_dir_all(&Base);
}

use Hosted::{
	Cache::Manager::Manager,
	Stage::{
		Cache::{
			Files_Current_At,
			Identity,
			Marker,
			Objects_Directory,
			Output,
			Output_State,
			Probe,
			Probe_Restore,
			Read_Object,
			Record,
			Store_Object,
		},
		Why_Rebuilt,
	},
};
