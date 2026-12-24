//! # Eliminate::Test::Syntactic::MutKept: (4) Mutable binding is kept.

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;

#[test]
fn Fn() { assert_unchanged("fn f() { let mut X = 5; X += 1; g(X); }"); }
