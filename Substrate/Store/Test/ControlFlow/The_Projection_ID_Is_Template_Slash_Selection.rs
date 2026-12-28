//! # LibraryStore::Test::ControlFlow::The_Projection_ID_Is_Template_Slash_Selection: The Projection ID Is Template Slash Selection
//!
//! ## Contract
//!
//! - `Fn` pins the `The_Projection_ID_Is_Template_Slash_Selection` case as
//!   authored.

#[test]
fn Fn() {

	assert_eq!(
		FlowProjection::ID_Of::Fn("ControlFlow/Boot.Advance", "Desktop"),

		"ControlFlow/Boot.Advance/Desktop"
	);
}

use std::path::Path;

use LibraryStore::Lifecycle::{ControlFlow, FlowProjection};

use crate::Support::Shared::Scratch::Fn as Scratch;
