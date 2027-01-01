//! # Eliminate::Transform::Test::CloneKeptWhenBaseMovedThroughReceiver: A clone does not cross a move of its base into a call argument, even when
//!
//! the call is the receiver of another method call.

#[test]
fn CloneKeptWhenBaseMovedThroughReceiver() {

	AssertUnchanged(
		"fn f() { let X = A.b.clone(); B.send(A).unwrap(); dev_log!(\"{}\", X); }",
	);
}

use crate::{
	Contract::Options,
	Transform::Test::Support::{
		AssertEliminates::Fn as AssertEliminates,
		AssertUnchanged::Fn as AssertUnchanged,
		Normalise::Fn as Normalise,
		Transform::Fn as Transform,
	},
};
