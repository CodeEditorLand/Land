//! # Eliminate::Test::Syntactic::NonAdjacentCallKept: Assert a call initialiser with an intervening statement is unchanged.

#[test]
fn Fn() {

	assert_unchanged(
		r#"fn f() {
            let X = a();
            b();
            g(X);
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
