//! # Eliminate::Transform::Test::MutKept: A `mut` binding is kept even when it is read once.

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;

#[test]
fn MutKept() { AssertUnchanged("fn f() { let mut X = 5; X += 1; g(X); }"); }
