//! # Eliminate::Test::Syntactic::IndexOperandWrapped: Assert an inlined reference operand is parenthesised as an index base.

#[test]
fn Fn() {

	assert_eliminates(
		r#"fn f() {
            let X = &a;
            let _ = X[0];
        }"#,
		r#"fn f() {
            let _ = (&a)[0];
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
