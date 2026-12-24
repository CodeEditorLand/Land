//! # Eliminate::Transform::Test::Support::AssertEliminates: Assert the inliner rewrites `Input` to the rendering of `Expected`.

pub fn Fn(Input:&str, Expected:&str) {
	assert_eq!(Transform(Input), Normalise(Expected));
}

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;
