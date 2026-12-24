//! # Eliminate::Test::Syntactic::MutKept: (4) Mutable binding is kept.

#[test]
fn Fn() { assert_unchanged("fn f() { let mut X = 5; X += 1; g(X); }"); }

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	AssertEliminates::Fn as assert_eliminates,
	AssertUnchanged::Fn as assert_unchanged,
	Norm::Fn as norm,
	Transform::Fn as transform,
	TransformWith::Fn as transform_with,
};
