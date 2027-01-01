//! # Eliminate::Test::Syntactic::Support::AssertEliminates: Assert the transform output equals the normalised expected source.

pub fn Fn(Input: &str, Expected: &str) {
	assert_eq!(transform(Input), norm(Expected));
}

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	AssertUnchanged::Fn as assert_unchanged,
	Norm::Fn as norm,
	Transform::Fn as transform,
	TransformWith::Fn as transform_with,
};
