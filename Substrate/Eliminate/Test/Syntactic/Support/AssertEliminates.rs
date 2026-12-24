//! # Eliminate::Test::Syntactic::Support::AssertEliminates: Assert the transform output equals the normalised expected source.

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;

pub fn Fn(Input:&str, Expected:&str) {
	assert_eq!(transform(Input), norm(Expected));
}
