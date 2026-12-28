//! # Eliminate::Test::Syntactic::ReferenceOperandWrapped: Assert an inlined reference operand is parenthesised under `&`.

#[test]
fn Fn() {

	assert_eliminates(
		r#"fn f() {
            let X = &a;
            let _ = &X;
        }"#,
		r#"fn f() {
            let _ = &(&a);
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
