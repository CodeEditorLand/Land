//! # Eliminate::Test::Syntactic::DestructuringKept: (5) Destructuring pattern is kept.

#[test]
fn Fn() { assert_unchanged("fn f() { let (A, B) = pair; g(A); }"); }

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	AssertEliminates::Fn as assert_eliminates,
	AssertUnchanged::Fn as assert_unchanged,
	Norm::Fn as norm,
	Transform::Fn as transform,
	TransformWith::Fn as transform_with,
};
