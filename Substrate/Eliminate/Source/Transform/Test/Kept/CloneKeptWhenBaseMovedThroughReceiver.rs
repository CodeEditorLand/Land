//! # Eliminate::Transform::Test::CloneKeptWhenBaseMovedThroughReceiver: A clone does not cross a move of its base into a call argument, even when
//!
//! the call is the receiver of another method call.

#[test]
fn CloneKeptWhenBaseMovedThroughReceiver() {
	AssertUnchanged(
		"fn f() { let X = A.b.clone(); B.send(A).unwrap(); dev_log!(\"{}\", X); }",
	);
}

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;
