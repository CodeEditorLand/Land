//! # Eliminate::Test::Syntactic::BorrowInlined: (20) Borrow (`&expr`) initialiser is inlined.

#[test]
fn Fn() {

	assert_eliminates(
		"fn f() { let X = &foo; bar(X); }",

		"fn f() { bar(&foo); }",
	);
}

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	AssertEliminates::Fn as assert_eliminates,
	AssertUnchanged::Fn as assert_unchanged,
	Norm::Fn as norm,
	Transform::Fn as transform,
	TransformWith::Fn as transform_with,
};
