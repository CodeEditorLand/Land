//! # Eliminate::Transform::Test::BlockConstInlined: A block-level `const` used once is inlined into its read.

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;

#[test]
fn BlockConstInlined() {
	AssertEliminates(
		"fn f() { const N: usize = 5; g(N); }",
		"fn f() { g({ let Eliminated: usize = 5; Eliminated }); }",
	);
}
