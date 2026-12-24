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

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;
