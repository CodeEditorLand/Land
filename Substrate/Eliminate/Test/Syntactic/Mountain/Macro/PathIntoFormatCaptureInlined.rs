//! # Eliminate::Test::Syntactic::PathIntoFormatCaptureInlined: Assert a bare path initialiser is spliced into a `{X}` format capture.

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;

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
