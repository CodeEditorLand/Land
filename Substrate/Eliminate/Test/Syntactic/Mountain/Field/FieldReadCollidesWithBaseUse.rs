//! # Eliminate::Test::Syntactic::FieldReadCollidesWithBaseUse: Assert a field read is not spliced next to another use of its base: the
//!
//! statement moves `A` before reading the field.

#[test]
fn Fn() { assert_unchanged("fn f() { let X = A.b; g(A, X); }"); }

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	AssertEliminates::Fn as assert_eliminates,
	AssertUnchanged::Fn as assert_unchanged,
	Norm::Fn as norm,
	Transform::Fn as transform,
	TransformWith::Fn as transform_with,
};
