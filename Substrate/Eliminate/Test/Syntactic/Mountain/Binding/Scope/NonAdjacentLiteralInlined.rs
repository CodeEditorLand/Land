//! # Eliminate::Test::Syntactic::NonAdjacentLiteralInlined: Assert a literal binding is inlined across an intervening statement.

#[test]
fn Fn() {

	assert_eliminates(
		r#"fn f() {
            let X = 5;
            b();
            g(X);
        }"#,
		r#"fn f() {
            b();
            g(5);
        }"#,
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
