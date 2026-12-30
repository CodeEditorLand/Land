//! # Eliminate::Test::Syntactic::LoopBodySingleUseInlined: Assert a single-use binding read in a loop body is inlined into the loop.

#[test]
fn Fn() {

	assert_eliminates(
		r#"fn f(v: &[i32]) {
            let Label = "item";
            for _ in v {
                g(Label);
            }
        }"#,
		r#"fn f(v: &[i32]) {
            for _ in v {
                g("item");
            }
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
