//! # Eliminate::Transform::Test::ClosureCloneUnusedBaseInlined: A clone whose base is never used after the declaration may move into a
//!
//! closure.

#[test]
fn ClosureCloneUnusedBaseInlined() {
	AssertEliminates(
		"fn f() { let X = A.clone(); call(|| g(X)); }",
		"fn f() { call(|| g(A.clone())); }",
	);
}

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;
