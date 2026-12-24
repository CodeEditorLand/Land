//! # Eliminate::Transform::Test::MultiUseKept: A binding read by two statements is kept.

#[test]
fn MultiUseKept() {
	AssertUnchanged("fn f() { let X = foo(); bar(X); baz(X); }");
}

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;
