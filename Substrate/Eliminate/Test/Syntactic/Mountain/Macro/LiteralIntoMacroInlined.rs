//! # Eliminate::Test::Syntactic::LiteralIntoMacroInlined: Assert a literal initialiser is still spliced into a macro token stream.

#[test]
fn Fn() {
	assert_eliminates("fn f() { let X = 5; g!(X); }", "fn f() { g!(5); }");
}

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;
