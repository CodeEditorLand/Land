//! # LibraryStore::Test::ControlFlow::FlowProjection_Refuses_Bad_Rail_Output_Kind_Status_And_Digest: FlowProjection Refuses Bad Rail Output Kind Status And Digest
//!
//! ## Contract
//!
//! - `Fn` pins the `FlowProjection_Refuses_Bad_Rail_Output_Kind_Status_And_Digest` case as authored.

use std::path::Path;
use LibraryStore::Lifecycle::ControlFlow;
use LibraryStore::Lifecycle::FlowProjection;
use crate::Support::Shared::Scratch::Fn as Scratch;

#[test]
fn Fn() {
	let mut Each = FlowProjection::Defaults().remove(0);

	Each.Rails = vec![String::from("Rail/Capability.TauriIPC")];

	Each.Digest = FlowProjection::Digest_For::Fn(&Each);

	assert!(
		FlowProjection::Validate(Path::new(""), &Each).is_err(),
		"a rail must be Rail=State"
	);

	let mut Each = FlowProjection::Defaults().remove(0);

	Each.Output_Kind = String::from("Blob");

	Each.Digest = FlowProjection::Digest_For::Fn(&Each);

	assert!(FlowProjection::Validate(Path::new(""), &Each).is_err());

	let mut Each = FlowProjection::Defaults().remove(0);

	Each.Status = String::from("Maybe");

	Each.Digest = FlowProjection::Digest_For::Fn(&Each);

	assert!(FlowProjection::Validate(Path::new(""), &Each).is_err());

	let mut Each = FlowProjection::Defaults().remove(0);

	Each.Digest = String::from("0000");

	assert!(FlowProjection::Validate(Path::new(""), &Each).is_err());
}
