//! # Eliminate::Test::Syntactic::ClosureIntoShapeCallKept: Assert a closure initialiser passed into a macro call is unchanged.

#[test]
fn Fn() {

	assert_unchanged(
		r#"fn f() {
            let F = |a, b| a + b;
            let _ = T!(Map(Items, F));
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
