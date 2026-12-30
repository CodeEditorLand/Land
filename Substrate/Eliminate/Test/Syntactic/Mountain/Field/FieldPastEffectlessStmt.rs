//! # Eliminate::Test::Syntactic::FieldPastEffectlessStmt: Assert a field read moves past an effect-free statement.

#[test]
fn Fn() {

	assert_eliminates(
		r#"fn f() {
            let X = A.b;
            let Y = 5;
            g(X);
        }"#,
		r#"fn f() {
            let Y = 5;
            g(A.b);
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
