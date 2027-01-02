//! # Hosted::Test::StageCache::Record::RecordStoresDirectoryManifestAndRestoresAnotherWorktreeRoot: directory manifest storage and worktree repair
//!
//! ## Contract
//!
//! - `Fn`: a directory output is stored as its verified
//!   `Hosted::Digest::Tree::Manifest` at `trees/<tree-digest>` plus child file
//!   objects; another worktree root misses on `Probe` and is repaired to a
//!   `Hit` by `Probe_Restore`; a tampered page is repaired; a stale extra file,
//!   corrupt child object or corrupt manifest never hits; re-recording heals
//!   both objects.

/// Directory manifests and child objects are stored and repaired across
/// worktree roots.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Base = crate::Harness::Temporary::Fn("directory");

	let Workspace = Base.join("Workspace");

	let First_Root = Workspace.join("First");

	let Second_Root = Workspace.join("Second");

	std::fs::create_dir_all(&First_Root).expect("first root");

	std::fs::create_dir_all(&Second_Root).expect("second root");

	std::fs::write(Workspace.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.expect("workspace manifest");

	let At = "Documentation/Manual";

	let First_Dir = First_Root.join(At);

	std::fs::create_dir_all(First_Dir.join("Pages")).expect("manual tree");

	std::fs::write(First_Dir.join("README.md"), b"# Manual\n").expect("readme");

	std::fs::write(First_Dir.join("Pages").join("Guide.md"), b"# Guide\n")
		.expect("guide");

	let Digest = Hosted::Digest::Tree::Directory(&First_Dir)
		.expect("directory digest")
		.0;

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

	let Manifest =
		Read_Tree_Object(&Manager, &Digest).expect("stored manifest");

	assert_eq!(Hosted::Digest::Bytes::Fn(&Manifest), Digest);

	assert_eq!(
		Hosted::Digest::Tree::Parse_Manifest(&Manifest)
			.expect("manifest rows")
			.len(),
		2
	);

	assert!(Tree_Object_Path(&Manager, &Digest).expect("tree path").is_file());

	assert_eq!(Read_Object(&Manager, &Digest), None);

	let Second_Dir = Second_Root.join(At);

	assert_eq!(
		Outputs_Current_At(&Second_Root, &Marker.Outputs),
		Output_State::Missing
	);

	assert_eq!(
		Probe(&Other, &Identity, |Outputs| {
			Outputs_Current_At(&Second_Root, Outputs)
		})
		.Why(),
		Why_Rebuilt::Output_Missing
	);

	assert!(
		Probe_Restore(&Other, &Second_Root, &Identity, |Outputs| {
			Outputs_Current_At(&Second_Root, Outputs)
		})
		.Is_Hit()
	);

	assert_eq!(
		std::fs::read(Second_Dir.join("Pages").join("Guide.md"))
			.expect("restored guide"),
		b"# Guide\n"
	);

	assert_eq!(
		Hosted::Digest::Tree::Directory(&Second_Dir).expect("restored tree").0,
		Digest
	);

	// A tampered page is repaired from its verified object.
	std::fs::write(Second_Dir.join("README.md"), b"tampered\n")
		.expect("tamper page");

	assert_eq!(
		Outputs_Current_At(&Second_Root, &Marker.Outputs),
		Output_State::Changed
	);

	assert!(
		Probe_Restore(&Other, &Second_Root, &Identity, |Outputs| {
			Outputs_Current_At(&Second_Root, Outputs)
		})
		.Is_Hit()
	);

	assert_eq!(
		std::fs::read(Second_Dir.join("README.md")).expect("healed readme"),
		b"# Manual\n"
	);

	// A stale extra file makes the tree digest differ: no false hit.
	std::fs::write(Second_Dir.join("Stale.md"), b"stale\n")
		.expect("stale extra");

	let Stale = Probe_Restore(&Other, &Second_Root, &Identity, |Outputs| {
		Outputs_Current_At(&Second_Root, Outputs)
	});

	assert!(!Stale.Is_Hit());

	assert_eq!(Stale.Why(), Why_Rebuilt::Output_Changed);

	std::fs::remove_file(Second_Dir.join("Stale.md")).expect("remove stale");

	// A corrupt child object refuses the restore and leaves the miss.
	let Child = Hosted::Digest::Bytes::Fn(b"# Guide\n");

	std::fs::write(
		Object_Path(&Manager, &Child).expect("child path"),
		b"poisoned",
	)
	.expect("corrupt child");

	std::fs::remove_file(Second_Dir.join("Pages").join("Guide.md"))
		.expect("remove guide");

	assert_eq!(Read_Object(&Other, &Child), None);

	let Corrupt_Child =
		Probe_Restore(&Other, &Second_Root, &Identity, |Outputs| {
			Outputs_Current_At(&Second_Root, Outputs)
		});

	assert!(!Corrupt_Child.Is_Hit());

	assert_eq!(Corrupt_Child.Why(), Why_Rebuilt::Output_Missing);

	// Re-recording heals the corrupt child object; restore hits again.
	assert!(Record(&Manager, &First_Root, &Identity, &Marker));

	assert!(
		Probe_Restore(&Other, &Second_Root, &Identity, |Outputs| {
			Outputs_Current_At(&Second_Root, Outputs)
		})
		.Is_Hit()
	);

	// A corrupt manifest object never restores; re-recording heals it.
	std::fs::write(
		Tree_Object_Path(&Manager, &Digest).expect("tree path"),
		b"poisoned manifest",
	)
	.expect("corrupt manifest");

	std::fs::remove_dir_all(&Second_Dir).expect("remove restored tree");

	assert_eq!(Read_Tree_Object(&Other, &Digest), None);

	assert!(
		!Probe_Restore(&Other, &Second_Root, &Identity, |Outputs| {
			Outputs_Current_At(&Second_Root, Outputs)
		})
		.Is_Hit()
	);

	assert!(Record(&Manager, &First_Root, &Identity, &Marker));

	assert!(
		Probe_Restore(&Other, &Second_Root, &Identity, |Outputs| {
			Outputs_Current_At(&Second_Root, Outputs)
		})
		.Is_Hit()
	);

	let _ = std::fs::remove_dir_all(&Base);
}

use Hosted::{
	Cache::Manager::Manager,
	Stage::{
		Cache::{
			Identity,
			Marker,
			Object_Path,
			Output,
			Output_State,
			Outputs_Current_At,
			Probe,
			Probe_Restore,
			Read_Object,
			Read_Tree_Object,
			Record,
			Tree_Object_Path,
		},
		Why_Rebuilt,
	},
};
