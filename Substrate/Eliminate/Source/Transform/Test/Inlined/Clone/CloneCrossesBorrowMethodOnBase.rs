//! # Eliminate::Transform::Test::CloneCrossesBorrowMethodOnBase: A clone crosses a borrow-only method call on its base.

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;

#[test]
fn CloneCrossesBorrowMethodOnBase() {
	AssertEliminates(
		"fn f() { let X = A.clone(); let n = A.len(); g(X, n); }",
		"fn f() { let n = A.len(); g(A.clone(), n); }",
	);
}
