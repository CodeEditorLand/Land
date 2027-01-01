//! # Eliminate::Test::Syntactic::GuardMatchIntoAwaitArgumentKept: Assert a guard-holding match initialiser is not merged into an awaited
//!
//! call's argument: the guard temporary would live across the await.

#[test]
fn Fn() {

	assert_unchanged(
		r#"async fn f(State: &Mutex<State>) -> String {
            let Body = match State.lock() {
                Ok(State) => State.JSON(),
                Err(_) => String::from("{}"),
            };

            return Respond(Stream, 200, "application/json", Body.as_bytes()).await;
        }"#,
	);
}

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	AssertEliminates::Fn as assert_eliminates,
	AssertUnchanged::Fn as assert_unchanged,
	Norm::Fn as norm,
	Transform::Fn as transform,
	TransformWith::Fn as transform_with,
};
