//! # Eliminate::Transform::Test::TopConstInlined: A private top-level `const` used once is inlined into its read.

#[test]
fn TopConstInlined() {
	AssertEliminates(
		"const N: usize = 5;\n\nfn f() { g(N); }",
		"fn f() { g({ let Eliminated: usize = 5; Eliminated }); }",
	);
}

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;
