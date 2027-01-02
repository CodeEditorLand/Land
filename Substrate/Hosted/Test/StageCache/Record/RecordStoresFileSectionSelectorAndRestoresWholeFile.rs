//! # Hosted::Test::StageCache::Record::RecordStoresFileSectionSelectorAndRestoresWholeFile: file section selector restores the whole file
//!
//! ## Contract
//!
//! - `Fn`: a `file#Selector` output is stored and restored as the whole file at
//!   the path before `#`, and a corrupt object never restores.

/// A `file#Selector` output stores and restores the whole file before `#`.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = crate::Harness::Temporary::Fn("file-section");

	let Manager = crate::Harness::ManagerOf::Fn(&Root);

	let At =
		"Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts#RouteFacts";

	let Path = "Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts";

	let Content = b"export const RouteFacts = [];\n";

	let File = Root.join(Path);

	std::fs::create_dir_all(File.parent().expect("parent"))
		.expect("create output directory");

	std::fs::write(&File, Content).expect("write policy");

	let Digest = Hosted::Digest::Bytes::Fn(Content);

	let Identity = crate::Harness::IdentityOf::Fn(
		"generator/1",
		"input-a",
		"configuration-a",
	);

	let Marker = crate::Harness::MarkerOf::Fn(
		&Identity,
		vec![Output { At: At.to_string(), Digest: Digest.clone() }],
	);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert_eq!(
		Read_Object(&Manager, &Digest).as_deref(),
		Some(Content.as_slice())
	);

	assert_eq!(
		Outputs_Current_At(&Root, &Marker.Outputs),
		Output_State::Current
	);

	std::fs::remove_file(&File).expect("remove policy");

	assert_eq!(
		Outputs_Current_At(&Root, &Marker.Outputs),
		Output_State::Missing
	);

	assert_eq!(
		Probe(&Manager, &Identity, |Outputs| {
			Outputs_Current_At(&Root, Outputs)
		})
		.Why(),
		Why_Rebuilt::Output_Missing
	);

	assert!(
		Probe_Restore(&Manager, &Root, &Identity, |Outputs| {
			Outputs_Current_At(&Root, Outputs)
		})
		.Is_Hit()
	);

	assert_eq!(std::fs::read(&File).expect("restored policy"), Content);

	std::fs::write(&File, b"tampered\n").expect("tamper policy");

	assert_eq!(
		Outputs_Current_At(&Root, &Marker.Outputs),
		Output_State::Changed
	);

	assert!(
		Probe_Restore(&Manager, &Root, &Identity, |Outputs| {
			Outputs_Current_At(&Root, Outputs)
		})
		.Is_Hit()
	);

	assert_eq!(std::fs::read(&File).expect("healed policy"), Content);

	std::fs::remove_file(&File).expect("remove policy again");

	std::fs::write(
		Object_Path(&Manager, &Digest).expect("object path"),
		b"poisoned",
	)
	.expect("corrupt object");

	assert!(
		!Probe_Restore(&Manager, &Root, &Identity, |Outputs| {
			Outputs_Current_At(&Root, Outputs)
		})
		.Is_Hit()
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use std::path::Path;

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
			Record,
		},
		Why_Rebuilt,
	},
};
