//! # Eliminate::Test::Syntactic::Support::Transform: Run the elimination transform and return the output (or the pretty-printed
//!
//! original if nothing changed).

pub fn Fn(Source:&str) -> String {

	transform_with(Source, Options::Struct::Default())
}

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	AssertEliminates::Fn as assert_eliminates,
	AssertUnchanged::Fn as assert_unchanged,
	Norm::Fn as norm,
	TransformWith::Fn as transform_with,
};
