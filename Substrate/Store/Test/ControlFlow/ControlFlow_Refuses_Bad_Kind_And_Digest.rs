//! # LibraryStore::Test::ControlFlow::ControlFlow_Refuses_Bad_Kind_And_Digest: ControlFlow Refuses Bad Kind And Digest
//!
//! ## Contract
//!
//! - `Fn` pins the `ControlFlow_Refuses_Bad_Kind_And_Digest` case as authored.

use std::path::Path;
use LibraryStore::Lifecycle::ControlFlow;
use LibraryStore::Lifecycle::FlowProjection;
use crate::Support::Shared::Scratch::Fn as Scratch;

#[test]
fn Fn() {
	let mut Each = ControlFlow::Defaults().remove(0);

	Each.Kind = String::from("Goto");

	Each.Digest = ControlFlow::Digest_For::Fn(&Each);

	assert!(ControlFlow::Validate(Path::new(""), &Each).is_err());

	let mut Each = ControlFlow::Defaults().remove(0);

	Each.Digest = String::from("0000");

	assert!(ControlFlow::Validate(Path::new(""), &Each).is_err());
}
