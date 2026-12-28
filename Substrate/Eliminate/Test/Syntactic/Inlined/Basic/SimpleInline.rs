//! # Eliminate::Test::Syntactic::SimpleInline: (1) A plain literal is inlined at its single use site.

#[test]
fn Fn() {

	assert_eliminates("fn f() { let X = 5; g(X); }", "fn f() { g(5); }");
}

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	AssertEliminates::Fn as assert_eliminates,
	AssertUnchanged::Fn as assert_unchanged,
	Norm::Fn as norm,
	Transform::Fn as transform,
	TransformWith::Fn as transform_with,
};
