//! # Eliminate::Test::Syntactic::SizeThresholdKept: (22) Initialiser exceeding `MaxSize` is kept.

#[test]
fn Fn() {
	assert!(
		Transform::Apply::Preserve::Fn(
			"fn f() { let X = a + b + c + d + e + f + g + h + i + j; \
			 use_x(X); }",
			&Options::Struct { MaxSize:5, ..Options::Struct::Default() }
		)
		.expect("transform")
		.is_none(),
		"oversized initialiser should not be inlined"
	);
}

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;
