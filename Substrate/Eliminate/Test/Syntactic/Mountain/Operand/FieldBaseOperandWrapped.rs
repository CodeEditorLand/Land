//! # Eliminate::Test::Syntactic::FieldBaseOperandWrapped: Assert an inlined reference operand is parenthesised as a field base.

#[test]
fn Fn() {

	assert_eliminates(
		r#"fn f() {
            let X = &a;
            let _ = X.Foo;
        }"#,
		r#"fn f() {
            let _ = (&a).Foo;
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
