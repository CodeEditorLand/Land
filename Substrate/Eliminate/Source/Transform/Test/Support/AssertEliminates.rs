//! # Eliminate::Transform::Test::Support::AssertEliminates: Assert the inliner rewrites `Input` to the rendering of `Expected`.

pub fn Fn(Input: &str, Expected: &str) {
	assert_eq!(Transform(Input), Normalise(Expected));
}

use crate::{
	Contract::Options,
	Transform::Test::Support::{
		AssertUnchanged::Fn as AssertUnchanged,
		Normalise::Fn as Normalise,
		Transform::Fn as Transform,
	},
};
