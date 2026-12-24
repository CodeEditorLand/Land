//! # Eliminate::Test::Syntactic::ReferenceIntoMacroKept: Assert a reference initialiser is not spliced into a macro token stream:
//!
//! the macro's expansion decides how it borrows the value.

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;

#[test]
fn Fn() {
	assert_unchanged("fn f() { let X = &a; g!(X); }");
}
