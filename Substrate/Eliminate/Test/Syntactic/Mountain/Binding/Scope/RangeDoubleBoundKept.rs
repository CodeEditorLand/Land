//! # Eliminate::Test::Syntactic::RangeDoubleBoundKept: Assert a binding read in both range bounds is unchanged.

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;

#[test]
fn Fn() {
	assert_unchanged(
		r#"fn find_free_port() -> u16 {
            let StartPort = 9000u16;
            for Port in StartPort..StartPort + 100 {
                if is_free(Port) { return Port; }
            }
            0
        }"#,
	);
}
