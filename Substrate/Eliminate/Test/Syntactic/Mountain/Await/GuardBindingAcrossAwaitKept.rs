//! # Eliminate::Test::Syntactic::GuardBindingAcrossAwaitKept: Assert a guard-holding match initialiser is not merged into a following
//!
//! match whose arms await: the guard temporary would live across the await.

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
