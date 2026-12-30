//! # Eliminate::Transform::Test::TopConstInlined: A private top-level `const` used once is inlined into its read.

#[test]
fn TopConstInlined() {

	AssertEliminates(
		"const N: usize = 5;\n\nfn f() { g(N); }",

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
