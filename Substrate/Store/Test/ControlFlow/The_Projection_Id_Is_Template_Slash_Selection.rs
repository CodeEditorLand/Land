//! # LibraryStore::Test::ControlFlow::The_Projection_Id_Is_Template_Slash_Selection: The Projection Id Is Template Slash Selection
//!
//! ## Contract
//!
//! - `Fn` pins the `The_Projection_Id_Is_Template_Slash_Selection` case as authored.

use std::path::Path;
use LibraryStore::Lifecycle::ControlFlow;
use LibraryStore::Lifecycle::FlowProjection;
use crate::Support::Shared::Scratch::Fn as Scratch;

#[test]
fn Fn() {
	assert_eq!(
		FlowProjection::Id_Of::Fn("ControlFlow/Boot.Advance", "Desktop"),
		"ControlFlow/Boot.Advance/Desktop"
	);
}
