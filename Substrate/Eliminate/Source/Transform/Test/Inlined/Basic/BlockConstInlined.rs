//! # Eliminate::Transform::Test::BlockConstInlined: A block-level `const` used once is inlined into its read.

#[test]
fn BlockConstInlined() {

	AssertEliminates(
		"fn f() { const N: usize = 5; g(N); }",

		"fn f() { g({ let Eliminated: usize = 5; Eliminated }); }",
	);
}

use crate::{
	Contract::Options,
	Transform::Test::Support::{
		AssertEliminates::Fn as AssertEliminates,
		AssertUnchanged::Fn as AssertUnchanged,
		Normalise::Fn as Normalise,
		Transform::Fn as Transform,
	},
};
