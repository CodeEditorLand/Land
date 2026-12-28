//! # Eliminate::Test::Syntactic::GuardBindingAcrossAwaitKept: Assert a guard-holding match initialiser is not merged into a following
//!
//! match whose arms await: the guard temporary would live across the await.

#[test]
fn Fn() {

	assert_unchanged(
		r#"async fn f(Entry: &Entry) {
            let Target = match Entry.Bound.lock() {
                Ok(Guard) => Guard.clone(),
                Err(_) => Target::Unbound,
            };

            match Target {
                Target::Search(SearchID) => {
                    send(SearchID).await;
                },

                _ => {},
            }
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
