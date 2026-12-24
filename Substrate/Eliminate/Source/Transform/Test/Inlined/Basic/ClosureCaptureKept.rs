//! # Eliminate::Transform::Test::ClosureCaptureKept: The closure value itself is single-use and inlines; the binding it
//!
//! captures (`X = heavy()`) is not moved into the closure body.

#[test]
fn ClosureCaptureKept() {
	AssertEliminates(
		"fn f() { let X = heavy(); let F = move || X; call(F); }",
		"fn f() { let X = heavy(); call(move || X); }",
	);
}

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;
