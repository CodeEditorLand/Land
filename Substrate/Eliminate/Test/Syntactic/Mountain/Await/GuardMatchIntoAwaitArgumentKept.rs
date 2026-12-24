//! # Eliminate::Test::Syntactic::GuardMatchIntoAwaitArgumentKept: Assert a guard-holding match initialiser is not merged into an awaited
//!
//! call's argument: the guard temporary would live across the await.

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;

#[test]
fn Fn() {
	assert_unchanged(
		r#"async fn f(State: &Mutex<State>) -> String {
            let Body = match State.lock() {
                Ok(State) => State.Json(),
                Err(_) => String::from("{}"),
            };

            return Respond(Stream, 200, "application/json", Body.as_bytes()).await;
        }"#,
	);
}
