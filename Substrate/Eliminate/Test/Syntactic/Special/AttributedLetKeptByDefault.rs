//! # Eliminate::Test::Syntactic::AttributedLetKeptByDefault: `InlineComments = false` (default) keeps a binding with an attribute.

#[test]
fn Fn() {

	assert!(
		Transform::Apply::Preserve::Fn(
			r#"fn f() {
        #[allow(unused)]
        let X = 5;

        g(X);
    }"#,
			&Options::Struct::Default()
		)
		.unwrap()
		.is_none(),

		"attributed let should not be inlined by default"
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
