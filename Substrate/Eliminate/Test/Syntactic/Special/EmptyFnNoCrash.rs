//! # Eliminate::Test::Syntactic::EmptyFnNoCrash: (18) Empty function body does not panic.

#[test]
fn Fn() { assert_unchanged("fn foo() {}"); }

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	AssertEliminates::Fn as assert_eliminates,
	AssertUnchanged::Fn as assert_unchanged,
	Norm::Fn as norm,
	Transform::Fn as transform,
	TransformWith::Fn as transform_with,
};
