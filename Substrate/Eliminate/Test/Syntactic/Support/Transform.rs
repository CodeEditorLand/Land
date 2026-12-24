//! # Eliminate::Test::Syntactic::Support::Transform: Run the elimination transform and return the output (or the pretty-printed
//!
//! original if nothing changed).

pub fn Fn(Source:&str) -> String {
	transform_with(Source, Options::Struct::Default())
}

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;
