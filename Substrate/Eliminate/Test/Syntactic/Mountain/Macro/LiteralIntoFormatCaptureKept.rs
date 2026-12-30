//! # Eliminate::Test::Syntactic::LiteralIntoFormatCaptureKept: Assert a literal initialiser is not spliced into a `{X}` format capture:
//!
//! the capture grammar accepts only a bare identifier.

#[test]
fn Fn() {

	assert_unchanged(
		r#"fn f(Path: &str) -> String {
            let Base = "Element/WindServiceHandlers";
            format!("{Base}/{Path}")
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
