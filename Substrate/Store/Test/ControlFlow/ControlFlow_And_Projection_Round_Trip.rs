//! # LibraryStore::Test::ControlFlow::ControlFlow_And_Projection_Round_Trip: ControlFlow And Projection Round Trip
//!
//! ## Contract
//!
//! - `Fn` pins the `ControlFlow_And_Projection_Round_Trip` case as authored.

use std::path::Path;
use LibraryStore::Lifecycle::ControlFlow;
use LibraryStore::Lifecycle::FlowProjection;
use crate::Support::Shared::Scratch::Fn as Scratch;

#[test]
fn Fn() {
	let At = Scratch("control-flow");

	ControlFlow::Write(&At, &ControlFlow::Defaults())
		.expect("writes templates");

	FlowProjection::Write(&At, &FlowProjection::Defaults())
		.expect("writes projections");

	assert_eq!(
		ControlFlow::Read(&At).expect("reads templates").len(),
		ControlFlow::Defaults().len()
	);

	assert_eq!(
		FlowProjection::Read(&At).expect("reads projections").len(),
		FlowProjection::Defaults().len()
	);

	let _ = std::fs::remove_file(&At);
}
