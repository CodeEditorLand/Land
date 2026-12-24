//! # Eliminate::Test::Syntactic::UnsafeNotInlined: (23) Binding whose initialiser is `unsafe { ... }` is kept.

#[test]
fn Fn() { assert_unchanged("fn f() { let X = unsafe { *ptr }; g(X); }"); }

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	AssertEliminates::Fn as assert_eliminates,
	AssertUnchanged::Fn as assert_unchanged,
	Norm::Fn as norm,
	Transform::Fn as transform,
	TransformWith::Fn as transform_with,
};
