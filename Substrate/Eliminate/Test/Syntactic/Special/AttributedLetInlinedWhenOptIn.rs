//! # Eliminate::Test::Syntactic::AttributedLetInlinedWhenOptIn: `InlineComments = true` allows a binding with an attribute to be inlined.

#[test]
fn Fn() {

	assert_eq!(
		transform_with(
			r#"fn f() {
        #[allow(unused)]
        let X = 5;

        g(X);
    }"#,
			Options::Struct {
				InlineComments:true,
				..Options::Struct::Default()
			}
		),

		norm("fn f() { g(5); }")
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
