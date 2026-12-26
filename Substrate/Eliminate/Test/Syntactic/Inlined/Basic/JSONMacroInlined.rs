//! # Eliminate::Test::Syntactic::JSONMacroInlined: (12) A macro-call initialiser is kept - no inlining across macro
//!
//!      boundaries.

#[test]
fn Fn() {

	assert_eliminates(
		r#"fn f() { let Dto = json!({ "k": val }); call(Dto); }"#,

		r#"fn f() { call(json!({ "k": val })); }"#,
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
