//! # Eliminate::Test::Syntactic::ReferenceIntoMacroKept: Assert a reference initialiser is not spliced into a macro token stream:
//!
//! the macro's expansion decides how it borrows the value.

#[test]
fn Fn() { assert_unchanged("fn f() { let X = &a; g!(X); }"); }

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	AssertEliminates::Fn as assert_eliminates,
	AssertUnchanged::Fn as assert_unchanged,
	Norm::Fn as norm,
	Transform::Fn as transform,
	TransformWith::Fn as transform_with,
};
