//! # Eliminate::Test::Syntactic::PathIntoFormatCaptureInlined: Assert a bare path initialiser is spliced into a `{X}` format capture.

#[test]
fn Fn() {

	assert_eliminates(
		r#"fn f() -> String {
            let Alias = Name;
            format!("{Alias}")
        }"#,
		r#"fn f() -> String {
            format!("{Name}")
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
