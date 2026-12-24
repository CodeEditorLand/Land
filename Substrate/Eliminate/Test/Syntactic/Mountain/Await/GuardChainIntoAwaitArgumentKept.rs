//! # Eliminate::Test::Syntactic::GuardChainIntoAwaitArgumentKept: Assert a method-chain initialiser borrowing a guard is not merged into an
//!
//! awaited call's argument: the chain's temporary would live across the await.

#[test]
fn Fn() {
	assert_unchanged(
		r#"async fn f(State: &Mutex<State>) -> String {
            let Body = State.lock().unwrap().Json();

            return Respond(Stream, 200, "application/json", Body.as_bytes()).await;
        }"#,
	);
}

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;
