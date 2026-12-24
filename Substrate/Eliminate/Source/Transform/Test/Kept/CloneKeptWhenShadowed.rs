//! # Eliminate::Transform::Test::CloneKeptWhenShadowed: A clone does not cross a shadow of its base.

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;

#[test]
fn CloneKeptWhenShadowed() {
	AssertUnchanged(
		"fn f() { let X = A.clone(); let A = other; take(A); take2(A); g(X); }",
	);
}
