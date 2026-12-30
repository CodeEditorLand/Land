//! # Eliminate::Test::Syntactic::QuoteInterpolationKept: Assert a binding interpolated in `quote!` is unchanged.

#[test]
fn Fn() {

	assert_unchanged(
		r#"fn f() {
            let X = 1 + 2;
            let _ = quote! { #X };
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
