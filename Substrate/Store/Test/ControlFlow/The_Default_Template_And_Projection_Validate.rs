//! # LibraryStore::Test::ControlFlow::The_Default_Template_And_Projection_Validate: The Default Template And Projection Validate
//!
//! ## Contract
//!
//! - `Fn` pins the `The_Default_Template_And_Projection_Validate` case as authored.

#[test]
fn Fn() {
	for Each in &ControlFlow::Defaults() {
		assert!(
			ControlFlow::Validate(Path::new(""), Each).is_ok(),
			"template `{}` validates",
			Each.ID
		);
	}

	for Each in &FlowProjection::Defaults() {
		assert!(
			FlowProjection::Validate(Path::new(""), Each).is_ok(),
			"projection `{}` validates",
			Each.ID
		);
	}
}

use std::path::Path;
use LibraryStore::Lifecycle::ControlFlow;
use LibraryStore::Lifecycle::FlowProjection;
use crate::Support::Shared::Scratch::Fn as Scratch;
